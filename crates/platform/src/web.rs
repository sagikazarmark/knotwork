//! Web implementation (`wasm32`): File System Access where the browser has it
//! (detected per call), `<a download>` otherwise; IndexedDB (database `knot`
//! v1, stores `autosave` and `recent`) for autosave and the recent list;
//! `localStorage` for prefs; the async Clipboard API; a hidden `<iframe>` (or a
//! new tab on WebKit) for printing PDFs; Web Share with copy fallback.
//!
//! Unstable or unevenly supported members (`showOpenFilePicker`,
//! `showSaveFilePicker`, `queryPermission`/`requestPermission`,
//! `createWritable`, `launchQueue`, `navigator.share`/`canShare`,
//! `navigator.clipboard`, `ClipboardItem`) are reached through
//! `js_sys::Reflect`, so no `web_sys_unstable_apis` cfg is needed. IndexedDB is
//! used through `web-sys` directly (no `idb` crate): every operation issues
//! its requests synchronously inside one transaction and awaits completion,
//! which avoids transactions auto-committing across `await` points.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use async_trait::async_trait;
use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{IdbDatabase, IdbObjectStore, IdbRequest, IdbTransaction, IdbTransactionMode};

use crate::store_common::{MAX_RECENT, MAX_SLOT_BYTES, MAX_SLOTS};
use crate::traits::*;
use crate::types::*;

// ---------------------------------------------------------------------------
// JS plumbing

fn window() -> Result<web_sys::Window> {
    web_sys::window().ok_or(Error::Unsupported("no window"))
}

fn get(obj: &JsValue, key: &str) -> JsValue {
    if obj.is_undefined() || obj.is_null() {
        return JsValue::UNDEFINED;
    }
    Reflect::get(obj, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED)
}

fn has(obj: &JsValue, key: &str) -> bool {
    let v = get(obj, key);
    !v.is_undefined() && !v.is_null()
}

fn set(obj: &JsValue, key: &str, value: &JsValue) {
    let _ = Reflect::set(obj, &JsValue::from_str(key), value);
}

fn method(obj: &JsValue, name: &'static str) -> Result<Function> {
    get(obj, name).dyn_into::<Function>().map_err(|_| Error::Unsupported(name))
}

fn call0(obj: &JsValue, name: &'static str) -> Result<JsValue> {
    method(obj, name)?.call0(obj).map_err(js_err)
}

fn call1(obj: &JsValue, name: &'static str, a: &JsValue) -> Result<JsValue> {
    method(obj, name)?.call1(obj, a).map_err(js_err)
}

async fn resolve(v: JsValue) -> std::result::Result<JsValue, JsValue> {
    JsFuture::from(Promise::resolve(&v)).await
}

async fn resolve_ok(v: JsValue) -> Result<JsValue> {
    resolve(v).await.map_err(js_err)
}

fn error_name(e: &JsValue) -> String {
    get(e, "name").as_string().unwrap_or_default()
}

/// Maps a thrown JS value to an [`Error`].
fn js_err(e: JsValue) -> Error {
    let name = error_name(&e);
    let message = get(&e, "message").as_string().or_else(|| e.as_string()).unwrap_or_else(|| format!("{e:?}"));
    match name.as_str() {
        "AbortError" => Error::Cancelled,
        "NotAllowedError" | "SecurityError" => Error::PermissionDenied,
        "NotFoundError" | "NotReadableError" => Error::NotFound(message),
        "QuotaExceededError" => Error::Quota,
        "TypeError" | "InvalidStateError" | "DataCloneError" => Error::Internal(format!("{name}: {message}")),
        "" => Error::Internal(message),
        _ => Error::Io(format!("{name}: {message}")),
    }
}

fn obj() -> JsValue {
    Object::new().into()
}

fn bytes_of(v: &JsValue) -> Vec<u8> {
    Uint8Array::new(v).to_vec()
}

fn blob(bytes: &[u8], mime: &str) -> Result<web_sys::Blob> {
    let parts = Array::of1(&Uint8Array::from(bytes));
    let bag = web_sys::BlobPropertyBag::new();
    bag.set_type(mime);
    web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &bag).map_err(js_err)
}

/// A promise with its resolve/reject functions.
fn deferred() -> (Promise, Function, Function) {
    let mut res = None;
    let mut rej = None;
    let p = Promise::new(&mut |a, b| {
        res = Some(a);
        rej = Some(b);
    });
    (p, res.expect("executor runs synchronously"), rej.expect("executor runs synchronously"))
}

fn later(ms: i32, f: impl FnOnce() + 'static) {
    if let Ok(w) = window() {
        let cb = Closure::once_into_js(f);
        let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), ms);
    }
}

fn user_agent() -> String {
    window().ok().and_then(|w| w.navigator().user_agent().ok()).unwrap_or_default()
}

/// WebKit engines (Safari, every iOS browser) do not print PDFs from iframes.
fn is_webkit() -> bool {
    let ua = user_agent();
    ua.contains("AppleWebKit") && !ua.contains("Chrome/") && !ua.contains("Chromium/")
}

// ---------------------------------------------------------------------------
// File System Access and downloads

fn fs_access_open() -> bool {
    window().is_ok_and(|w| has(&w, "showOpenFilePicker"))
}

fn fs_access_save() -> bool {
    window().is_ok_and(|w| has(&w, "showSaveFilePicker"))
}

/// `types: [{ description, accept: { mime: [".ext", …] } }]`.
fn picker_types(label: &str, mime: &str, exts: &[String]) -> JsValue {
    let accept = obj();
    let list: Array = exts.iter().map(|e| JsValue::from_str(&format!(".{e}"))).collect();
    set(&accept, if mime.is_empty() { "application/octet-stream" } else { mime }, &list);
    let t = obj();
    set(&t, "description", &JsValue::from_str(label));
    set(&t, "accept", &accept);
    Array::of1(&t).into()
}

fn filter_types(filter: &FileFilter) -> JsValue {
    let exts: Vec<String> = filter.extensions.iter().map(|e| (*e).to_owned()).collect();
    picker_types(filter.label, filter.mimes.first().copied().unwrap_or(""), &exts)
}

/// `showOpenFilePicker` → the chosen `FileSystemFileHandle`; `None` on cancel.
async fn fs_pick(filter: &FileFilter) -> Result<Option<JsValue>> {
    let opts = obj();
    set(&opts, "types", &filter_types(filter));
    set(&opts, "multiple", &JsValue::FALSE);
    match resolve(call1(&window()?.into(), "showOpenFilePicker", &opts)?).await {
        Ok(arr) => Ok(Some(Array::from(&arr).get(0)).filter(|h| !h.is_undefined())),
        Err(e) if error_name(&e) == "AbortError" => Ok(None),
        Err(e) => Err(js_err(e)),
    }
}

/// `showSaveFilePicker` → a `FileSystemFileHandle`; `None` on cancel.
async fn fs_save_picker(suggested: &str, types: JsValue) -> Result<Option<JsValue>> {
    let opts = obj();
    set(&opts, "suggestedName", &JsValue::from_str(suggested));
    set(&opts, "types", &types);
    match resolve(call1(&window()?.into(), "showSaveFilePicker", &opts)?).await {
        Ok(h) => Ok(Some(h)),
        Err(e) if error_name(&e) == "AbortError" => Ok(None),
        Err(e) => Err(js_err(e)),
    }
}

/// `queryPermission`, then `requestPermission` when needed.
async fn permission(handle: &JsValue, mode: &str) -> Result<bool> {
    if !has(handle, "queryPermission") {
        return Ok(true);
    }
    let opts = obj();
    set(&opts, "mode", &JsValue::from_str(mode));
    if resolve_ok(call1(handle, "queryPermission", &opts)?).await?.as_string().as_deref() == Some("granted") {
        return Ok(true);
    }
    if !has(handle, "requestPermission") {
        return Ok(false);
    }
    Ok(resolve_ok(call1(handle, "requestPermission", &opts)?).await?.as_string().as_deref() == Some("granted"))
}

async fn read_web_file(file: &web_sys::File) -> Result<(String, Vec<u8>, Option<String>)> {
    let buf = resolve_ok(file.array_buffer().into()).await?;
    let name = file.name();
    let mime = Some(file.type_()).filter(|m| !m.is_empty()).or_else(|| mime_for_name(&name).map(str::to_owned));
    Ok((name, bytes_of(&buf), mime))
}

async fn read_handle(handle: &JsValue) -> Result<(String, Vec<u8>, Option<String>)> {
    let file: web_sys::File =
        resolve_ok(call0(handle, "getFile")?).await?.dyn_into().map_err(|_| Error::Internal("getFile".into()))?;
    read_web_file(&file).await
}

async fn write_handle(handle: &JsValue, bytes: &[u8]) -> Result<()> {
    if !permission(handle, "readwrite").await? {
        return Err(Error::PermissionDenied);
    }
    let w = resolve_ok(call0(handle, "createWritable")?).await?;
    let written = async {
        resolve_ok(call1(&w, "write", &Uint8Array::from(bytes).into())?).await?;
        resolve_ok(call0(&w, "close")?).await
    }
    .await;
    if written.is_err()
        && let Ok(p) = call0(&w, "abort")
    {
        let _ = resolve(p).await;
    }
    written.map(drop)
}

fn web_handle(handle: JsValue) -> Handle {
    let name = get(&handle, "name").as_string().unwrap_or_default();
    Handle::new(name, None, Location::Web(handle))
}

/// Offers `bytes` as a download through `<a download>` and an object URL
/// (revoked after 60 s).
pub fn download(name: &str, mime: &str, bytes: &[u8]) -> Result<()> {
    let w = window()?;
    let doc = w.document().ok_or(Error::Unsupported("no document"))?;
    let url = web_sys::Url::create_object_url_with_blob(&blob(bytes, mime)?).map_err(js_err)?;
    let a: web_sys::HtmlAnchorElement =
        doc.create_element("a").map_err(js_err)?.dyn_into().map_err(|_| Error::Internal("anchor".into()))?;
    a.set_href(&url);
    a.set_download(name);
    let _ = a.set_attribute("style", "display:none");
    let body = doc.body().ok_or(Error::Unsupported("no body"))?;
    body.append_child(&a).map_err(js_err)?;
    a.click();
    a.remove();
    later(60_000, move || {
        let _ = web_sys::Url::revoke_object_url(&url);
    });
    Ok(())
}

async fn rfd_pick(filter: &FileFilter) -> Option<(String, Vec<u8>)> {
    let h = rfd::AsyncFileDialog::new().add_filter(filter.label, filter.extensions).pick_file().await?;
    Some((h.file_name(), h.read().await))
}

// ---------------------------------------------------------------------------
// IndexedDB

const DB_NAME: &str = "knot";
const DB_VERSION: u32 = 1;
const AUTOSAVE: &str = "autosave";
const RECENT: &str = "recent";

async fn request(req: &IdbRequest) -> Result<JsValue> {
    let (p, res, rej) = deferred();
    let r = req.clone();
    let ok = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        let _ = res.call1(&JsValue::NULL, &r.result().unwrap_or(JsValue::UNDEFINED));
    });
    let r = req.clone();
    let err = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        let e = r.error().ok().flatten().map(JsValue::from).unwrap_or_else(|| JsValue::from_str("IndexedDB error"));
        let _ = rej.call1(&JsValue::NULL, &e);
    });
    req.set_onsuccess(Some(ok.as_ref().unchecked_ref()));
    req.set_onerror(Some(err.as_ref().unchecked_ref()));
    let out = JsFuture::from(p).await.map_err(js_err);
    req.set_onsuccess(None);
    req.set_onerror(None);
    out
}

async fn complete(tx: &IdbTransaction) -> Result<()> {
    let (p, res, rej) = deferred();
    let ok = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        let _ = res.call0(&JsValue::NULL);
    });
    let t = tx.clone();
    let err = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        let e = t.error().map(JsValue::from).unwrap_or_else(|| JsValue::from_str("transaction aborted"));
        let _ = rej.call1(&JsValue::NULL, &e);
    });
    tx.set_oncomplete(Some(ok.as_ref().unchecked_ref()));
    tx.set_onerror(Some(err.as_ref().unchecked_ref()));
    tx.set_onabort(Some(err.as_ref().unchecked_ref()));
    let out = JsFuture::from(p).await.map(drop).map_err(js_err);
    tx.set_oncomplete(None);
    tx.set_onerror(None);
    tx.set_onabort(None);
    out
}

async fn open_db() -> Result<IdbDatabase> {
    let factory = window()?.indexed_db().map_err(js_err)?.ok_or(Error::Unsupported("IndexedDB"))?;
    let req = factory.open_with_u32(DB_NAME, DB_VERSION).map_err(js_err)?;
    let r = req.clone();
    let upgrade = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        if let Ok(db) = r.result() {
            let db: IdbDatabase = db.unchecked_into();
            // Version 1 is created from nothing: both stores, out-of-line keys.
            let _ = db.create_object_store(AUTOSAVE);
            let _ = db.create_object_store(RECENT);
        }
    });
    req.set_onupgradeneeded(Some(upgrade.as_ref().unchecked_ref()));
    let db = request(&req).await;
    req.set_onupgradeneeded(None);
    Ok(db?.unchecked_into())
}

fn num(v: &JsValue, key: &str) -> Option<f64> {
    get(v, key).as_f64()
}

fn opt_num(t: Option<Timestamp>) -> JsValue {
    t.map(|t| JsValue::from_f64(t as f64)).unwrap_or(JsValue::NULL)
}

fn by_seq_desc(mut records: Vec<JsValue>) -> Vec<JsValue> {
    records.sort_by(|a, b| num(b, "seq").unwrap_or(0.0).total_cmp(&num(a, "seq").unwrap_or(0.0)));
    records
}

// ---------------------------------------------------------------------------
// Store

/// The web [`DocumentStore`].
pub struct WebStore {
    db: RefCell<Option<IdbDatabase>>,
    clock: Rc<dyn Clock>,
    prefs: Option<Rc<dyn Prefs>>,
}

impl WebStore {
    /// A store using `clock` for timestamps and `prefs` for `recent.enabled`.
    pub fn new(clock: Rc<dyn Clock>, prefs: Option<Rc<dyn Prefs>>) -> Self {
        WebStore { db: RefCell::new(None), clock, prefs }
    }

    async fn db(&self) -> Result<IdbDatabase> {
        if let Some(db) = self.db.borrow().clone() {
            return Ok(db);
        }
        let db = open_db().await?;
        *self.db.borrow_mut() = Some(db.clone());
        // Ask once for persistent storage so autosaves survive eviction;
        // the answer only matters to the browser.
        if let Ok(w) = window() {
            let storage = get(&w.navigator(), "storage");
            if has(&storage, "persist") {
                let _ = call0(&storage, "persist");
            }
        }
        Ok(db)
    }

    async fn store(&self, name: &str, mode: IdbTransactionMode) -> Result<(IdbTransaction, IdbObjectStore)> {
        let db = self.db().await?;
        let tx = db.transaction_with_str_and_mode(name, mode).map_err(js_err)?;
        let store = tx.object_store(name).map_err(js_err)?;
        Ok((tx, store))
    }

    async fn get_all(&self, name: &str) -> Result<Vec<JsValue>> {
        let (_tx, store) = self.store(name, IdbTransactionMode::Readonly).await?;
        let all = request(&store.get_all().map_err(js_err)?).await?;
        Ok(Array::from(&all).iter().collect())
    }

    /// Records a file in the recent list; failures are logged, never returned.
    async fn touch_recent(&self, name: &str, handle: Option<&JsValue>) {
        if let Err(e) = self.try_touch_recent(name, handle).await {
            tracing::warn!(error = %e, "could not update the recent list");
        }
    }

    async fn try_touch_recent(&self, name: &str, handle: Option<&JsValue>) -> Result<()> {
        if !recent_enabled(self.prefs.as_deref()) {
            return Ok(());
        }
        let records = by_seq_desc(self.get_all(RECENT).await?);
        let seq = records.first().and_then(|r| num(r, "seq")).unwrap_or(0.0) + 1.0;
        let rec = obj();
        set(&rec, "name", &JsValue::from_str(name));
        set(&rec, "handle", handle.unwrap_or(&JsValue::NULL));
        set(&rec, "last_opened", &opt_num(self.clock.now()));
        set(&rec, "seq", &JsValue::from_f64(seq));
        let (tx, store) = self.store(RECENT, IdbTransactionMode::Readwrite).await?;
        store.put_with_key(&rec, &JsValue::from_str(name)).map_err(js_err)?;
        let others = records.iter().filter(|r| get(r, "name").as_string().as_deref() != Some(name));
        for old in others.skip(MAX_RECENT - 1) {
            store.delete(&get(old, "name")).map_err(js_err)?;
        }
        complete(&tx).await
    }

    async fn opened_from_handle(&self, handle: JsValue, writable: bool) -> Result<Opened> {
        let (name, bytes, mime) = read_handle(&handle).await?;
        let h = writable.then(|| Handle::new(name.clone(), None, Location::Web(handle.clone())));
        self.touch_recent(&name, writable.then_some(&handle)).await;
        Ok(Opened { bytes, handle: h, name, mime })
    }

    async fn open_source(&self, src: FileSource) -> Result<Opened> {
        let opened = match src {
            FileSource::Bytes { name, bytes, mime } => {
                let mime = mime.or_else(|| mime_for_name(&name).map(str::to_owned));
                Opened { bytes, handle: None, name, mime }
            }
            FileSource::WebFile(file) => {
                let (name, bytes, mime) = read_web_file(&file).await?;
                Opened { bytes, handle: None, name, mime }
            }
            FileSource::WebHandle(h) => {
                let writable = permission(&h, "readwrite").await.unwrap_or(false);
                if !writable && !permission(&h, "read").await? {
                    return Err(Error::PermissionDenied);
                }
                return self.opened_from_handle(h, writable).await;
            }
        };
        self.touch_recent(&opened.name, None).await;
        Ok(opened)
    }

    async fn pick(&self, filter: &FileFilter) -> Result<Option<(String, Vec<u8>, Option<String>, Option<JsValue>)>> {
        if fs_access_open() {
            let Some(h) = fs_pick(filter).await? else { return Ok(None) };
            let (name, bytes, mime) = read_handle(&h).await?;
            return Ok(Some((name, bytes, mime, Some(h))));
        }
        Ok(rfd_pick(filter).await.map(|(name, bytes)| {
            let mime = mime_for_name(&name).map(str::to_owned);
            (name, bytes, mime, None)
        }))
    }
}

#[async_trait(?Send)]
impl DocumentStore for WebStore {
    async fn open(&self, hint: OpenHint) -> Result<Option<Opened>> {
        match hint {
            OpenHint::Dialog { filter } => {
                let Some((name, bytes, mime, h)) = self.pick(&filter).await? else { return Ok(None) };
                self.touch_recent(&name, h.as_ref()).await;
                let handle = h.map(|h| Handle::new(name.clone(), None, Location::Web(h)));
                Ok(Some(Opened { bytes, handle, name, mime }))
            }
            OpenHint::Launch(LaunchFile(src)) | OpenHint::Dropped(DroppedFile(src)) => {
                self.open_source(src).await.map(Some)
            }
            OpenHint::Recent(entry) => match entry.handle.as_ref().map(Handle::location) {
                Some(Location::Web(h)) => self.open_source(FileSource::WebHandle(h.clone())).await.map(Some),
                _ => Err(Error::Unsupported("reopening a recent entry without a handle")),
            },
        }
    }

    async fn save(&self, handle: &Handle, bytes: &[u8]) -> Result<SaveOutcome> {
        match handle.location() {
            Location::Web(h) => {
                write_handle(h, bytes).await?;
                self.touch_recent(handle.name(), Some(h)).await;
                Ok(SaveOutcome::InPlace(handle.clone()))
            }
            _ => self.save_as(handle.name(), bytes).await,
        }
    }

    async fn save_as(&self, suggested: &str, bytes: &[u8]) -> Result<SaveOutcome> {
        if fs_access_save() {
            let Some(h) = fs_save_picker(suggested, filter_types(&KNOT_FILTER)).await? else {
                return Ok(SaveOutcome::Cancelled);
            };
            write_handle(&h, bytes).await?;
            let handle = web_handle(h.clone());
            self.touch_recent(handle.name(), Some(&h)).await;
            return Ok(SaveOutcome::InPlace(handle));
        }
        download(suggested, KNOT_MIME, bytes)?;
        self.touch_recent(suggested, None).await;
        Ok(SaveOutcome::Downloaded { name: suggested.to_owned() })
    }

    async fn autosave(&self, slot: SlotId, bytes: &[u8], origin: Option<&Handle>, name: &str) -> Result<()> {
        if bytes.len() > MAX_SLOT_BYTES {
            return Err(Error::Quota);
        }
        let records = by_seq_desc(self.get_all(AUTOSAVE).await?);
        let seq = records.first().and_then(|r| num(r, "seq")).unwrap_or(0.0) + 1.0;
        let rec = obj();
        set(&rec, "slot", &JsValue::from_str(slot.as_str()));
        set(&rec, "bytes", &Uint8Array::from(bytes).into());
        set(&rec, "saved_at", &opt_num(self.clock.now()));
        set(&rec, "origin_name", &JsValue::from_str(name));
        let origin = match origin.map(Handle::location) {
            Some(Location::Web(h)) => h.clone(),
            _ => JsValue::NULL,
        };
        set(&rec, "origin", &origin);
        set(&rec, "seq", &JsValue::from_f64(seq));
        set(&rec, "app_version", &JsValue::from_str(env!("CARGO_PKG_VERSION")));
        let (tx, store) = self.store(AUTOSAVE, IdbTransactionMode::Readwrite).await?;
        store.put_with_key(&rec, &JsValue::from_str(slot.as_str())).map_err(js_err)?;
        let others = records.iter().filter(|r| get(r, "slot").as_string().as_deref() != Some(slot.as_str()));
        for old in others.skip(MAX_SLOTS - 1) {
            store.delete(&get(old, "slot")).map_err(js_err)?;
        }
        complete(&tx).await
    }

    async fn recover(&self, slot: SlotId) -> Result<Option<Recovered>> {
        let (_tx, store) = self.store(AUTOSAVE, IdbTransactionMode::Readonly).await?;
        let rec = request(&store.get(&JsValue::from_str(slot.as_str())).map_err(js_err)?).await?;
        if rec.is_undefined() || rec.is_null() {
            return Ok(None);
        }
        let origin_name = get(&rec, "origin_name").as_string().unwrap_or_default();
        let origin = Some(get(&rec, "origin"))
            .filter(|h| !h.is_null() && !h.is_undefined())
            .map(|h| Handle::new(origin_name.clone(), None, Location::Web(h)));
        Ok(Some(Recovered {
            bytes: bytes_of(&get(&rec, "bytes")),
            saved_at: num(&rec, "saved_at").map(|t| t as Timestamp),
            origin_name,
            origin,
        }))
    }

    async fn list_recoverable(&self) -> Result<Vec<SlotInfo>> {
        Ok(by_seq_desc(self.get_all(AUTOSAVE).await?)
            .iter()
            .map(|r| SlotInfo {
                slot: SlotId(get(r, "slot").as_string().unwrap_or_default()),
                origin_name: get(r, "origin_name").as_string().unwrap_or_default(),
                saved_at: num(r, "saved_at").map(|t| t as Timestamp),
                size: num(&get(r, "bytes"), "length").unwrap_or(0.0) as usize,
            })
            .collect())
    }

    async fn clear_slot(&self, slot: SlotId) -> Result<()> {
        let (tx, store) = self.store(AUTOSAVE, IdbTransactionMode::Readwrite).await?;
        store.delete(&JsValue::from_str(slot.as_str())).map_err(js_err)?;
        complete(&tx).await
    }

    async fn recent(&self) -> Result<Vec<RecentEntry>> {
        Ok(by_seq_desc(self.get_all(RECENT).await?)
            .iter()
            .take(MAX_RECENT)
            .map(|r| {
                let name = get(r, "name").as_string().unwrap_or_default();
                let handle = Some(get(r, "handle"))
                    .filter(|h| !h.is_null() && !h.is_undefined())
                    .map(|h| Handle::new(name.clone(), None, Location::Web(h)));
                RecentEntry {
                    name,
                    handle,
                    last_opened: num(r, "last_opened").map(|t| t as Timestamp),
                    location_hint: None,
                    missing: false,
                }
            })
            .collect())
    }

    async fn forget_recent(&self, entry: Option<&RecentEntry>) -> Result<()> {
        let (tx, store) = self.store(RECENT, IdbTransactionMode::Readwrite).await?;
        match entry {
            None => drop(store.clear().map_err(js_err)?),
            Some(e) => drop(store.delete(&JsValue::from_str(&e.name)).map_err(js_err)?),
        }
        complete(&tx).await
    }

    async fn import_file(&self, filter: &FileFilter) -> Result<Option<Opened>> {
        Ok(self.pick(filter).await?.map(|(name, bytes, mime, h)| Opened {
            bytes,
            handle: h.map(|h| Handle::new(name.clone(), None, Location::Web(h))),
            name,
            mime,
        }))
    }

    async fn export(&self, suggested: &str, mime: &str, bytes: &[u8]) -> Result<ExportOutcome> {
        if fs_access_save() {
            let (label, exts) = FileFilter::for_export(suggested, mime);
            let Some(h) = fs_save_picker(suggested, picker_types(&label, mime, &exts)).await? else {
                return Ok(ExportOutcome::Cancelled);
            };
            write_handle(&h, bytes).await?;
            return Ok(ExportOutcome::Saved(web_handle(h)));
        }
        download(suggested, mime, bytes)?;
        Ok(ExportOutcome::Downloaded { name: suggested.to_owned() })
    }
}

/// Registers `f` as the PWA `launchQueue` consumer (Chromium `file_handlers`);
/// returns false when the browser has no launch queue.
pub fn on_launch(mut f: impl FnMut(LaunchFile) + 'static) -> bool {
    let Ok(w) = window() else { return false };
    let queue = get(&w, "launchQueue");
    if queue.is_undefined() || queue.is_null() {
        return false;
    }
    let consumer = Closure::<dyn FnMut(JsValue)>::new(move |params: JsValue| {
        for h in Array::from(&get(&params, "files")).iter() {
            f(LaunchFile::web_handle(h));
        }
    });
    let ok = call1(&queue, "setConsumer", consumer.as_ref()).is_ok();
    // The consumer lives as long as the page.
    consumer.forget();
    ok
}

/// The files of a drop event's `DataTransfer`.
pub fn dropped_files(dt: &web_sys::DataTransfer) -> Vec<DroppedFile> {
    let Some(list) = dt.files() else { return Vec::new() };
    (0..list.length()).filter_map(|i| list.get(i)).map(DroppedFile::web_file).collect()
}

// ---------------------------------------------------------------------------
// Clipboard

/// `navigator.clipboard`, with `ClipboardItem` where supported.
#[derive(Debug, Default)]
pub struct WebClipboard;

fn clipboard() -> Result<JsValue> {
    let c = get(&window()?.navigator(), "clipboard");
    if c.is_undefined() || c.is_null() { Err(Error::Unsupported("clipboard")) } else { Ok(c) }
}

fn clipboard_item_ctor() -> Option<Function> {
    let w = window().ok()?;
    get(&w, "ClipboardItem").dyn_into::<Function>().ok()
}

fn clipboard_supports(mime: &str) -> bool {
    let Some(ctor) = clipboard_item_ctor() else { return false };
    match get(&ctor, "supports").dyn_into::<Function>() {
        Ok(f) => f.call1(&ctor, &JsValue::from_str(mime)).ok().and_then(|v| v.as_bool()).unwrap_or(false),
        // No `ClipboardItem.supports`: only PNG and text are universally accepted.
        Err(_) => mime == "image/png" || mime == "text/plain",
    }
}

async fn write_items(items: &[(&str, web_sys::Blob)]) -> Result<()> {
    let ctor = clipboard_item_ctor().ok_or(Error::Unsupported("ClipboardItem"))?;
    let data = obj();
    for (mime, b) in items {
        set(&data, mime, b);
    }
    let item = Reflect::construct(&ctor, &Array::of1(&data)).map_err(js_err)?;
    resolve_ok(call1(&clipboard()?, "write", &Array::of1(&item).into())?).await.map(drop)
}

#[async_trait(?Send)]
impl Clipboard for WebClipboard {
    async fn write_text(&self, text: &str) -> Result<()> {
        resolve_ok(call1(&clipboard()?, "writeText", &JsValue::from_str(text))?).await.map(drop)
    }

    async fn write_svg(&self, svg: &str) -> Result<()> {
        if clipboard_supports("image/svg+xml") {
            let items = [
                ("image/svg+xml", blob(svg.as_bytes(), "image/svg+xml")?),
                ("text/plain", blob(svg.as_bytes(), "text/plain")?),
            ];
            match write_items(&items).await {
                Ok(()) => return Ok(()),
                Err(Error::PermissionDenied) => return Err(Error::PermissionDenied),
                Err(e) => tracing::debug!(error = %e, "SVG clipboard item rejected; writing text"),
            }
        }
        self.write_text(svg).await
    }

    async fn write_png(&self, png: &[u8]) -> Result<()> {
        write_items(&[("image/png", blob(png, "image/png")?)]).await
    }

    async fn read_text(&self) -> Result<Option<String>> {
        let t = resolve_ok(call0(&clipboard()?, "readText")?).await?;
        Ok(t.as_string().filter(|s| !s.is_empty()))
    }
}

// ---------------------------------------------------------------------------
// Printer

/// Prints PDFs from a hidden iframe (a new tab on WebKit) and the page with `window.print()`.
#[derive(Debug, Default)]
pub struct WebPrinter;

#[async_trait(?Send)]
impl Printer for WebPrinter {
    async fn print_pdf(&self, pdf: &[u8], title: &str) -> Result<PrintOutcome> {
        let w = window()?;
        let url = web_sys::Url::create_object_url_with_blob(&blob(pdf, "application/pdf")?).map_err(js_err)?;
        if is_webkit() {
            let tab = w.open_with_url_and_target(&url, "_blank").map_err(js_err)?;
            later(60_000, move || {
                let _ = web_sys::Url::revoke_object_url(&url);
            });
            return match tab {
                Some(_) => Ok(PrintOutcome::OpenedViewer),
                None => Err(Error::PermissionDenied), // pop-up blocked
            };
        }
        let doc = w.document().ok_or(Error::Unsupported("no document"))?;
        let frame: web_sys::HtmlIFrameElement =
            doc.create_element("iframe").map_err(js_err)?.dyn_into().map_err(|_| Error::Internal("iframe".into()))?;
        let _ = frame.set_attribute("style", "visibility:hidden;position:absolute;width:0;height:0;border:0");
        let _ = frame.set_attribute("title", title);
        let (loaded, res, _rej) = deferred();
        let onload = Closure::<dyn FnMut(JsValue)>::new(move |_| {
            let _ = res.call0(&JsValue::NULL);
        });
        frame.set_onload(Some(onload.as_ref().unchecked_ref()));
        frame.set_src(&url);
        doc.body().ok_or(Error::Unsupported("no body"))?.append_child(&frame).map_err(js_err)?;
        let _ = JsFuture::from(loaded).await;
        frame.set_onload(None);
        let printed =
            frame.content_window().ok_or(Error::Internal("iframe has no window".into()))?.print().map_err(js_err);
        let f = frame.clone();
        later(60_000, move || {
            f.remove();
            let _ = web_sys::Url::revoke_object_url(&url);
        });
        printed.map(|()| PrintOutcome::Dialog)
    }

    async fn print_current_page(&self) -> Result<PrintOutcome> {
        window()?.print().map_err(js_err)?;
        Ok(PrintOutcome::Dialog)
    }
}

// ---------------------------------------------------------------------------
// Share

/// Web Share where `navigator.canShare` accepts the payload; otherwise copies.
pub struct WebShare {
    clipboard: Rc<dyn Clipboard>,
}

impl WebShare {
    /// Falls back to copying through `clipboard`.
    pub fn new(clipboard: Rc<dyn Clipboard>) -> Self {
        WebShare { clipboard }
    }
}

#[async_trait(?Send)]
impl Share for WebShare {
    /// `<origin><path>#k=<code>`.
    fn url(&self, code: &str) -> String {
        let base = window()
            .ok()
            .map(|w| w.location())
            .and_then(|l| Some(format!("{}{}", l.origin().ok()?, l.pathname().ok()?)))
            .unwrap_or_else(|| DEFAULT_SHARE_BASE.to_owned());
        knotwork_format::compact::url(code, &base)
    }

    async fn share(&self, title: &str, text: &str, url: &str) -> Result<ShareOutcome> {
        let nav: JsValue = window()?.navigator().into();
        if has(&nav, "share") {
            let data = obj();
            set(&data, "title", &JsValue::from_str(title));
            set(&data, "text", &JsValue::from_str(text));
            set(&data, "url", &JsValue::from_str(url));
            let can =
                !has(&nav, "canShare") || call1(&nav, "canShare", &data).ok().and_then(|v| v.as_bool()) == Some(true);
            if can {
                match resolve(call1(&nav, "share", &data)?).await {
                    Ok(_) => return Ok(ShareOutcome::Shared),
                    Err(e) if error_name(&e) == "AbortError" => return Err(Error::Cancelled),
                    Err(e) => tracing::debug!(error = ?e, "Web Share failed; copying instead"),
                }
            }
        }
        match self.clipboard.write_text(url).await {
            Ok(()) => Ok(ShareOutcome::Copied),
            Err(Error::Unsupported(_)) => Ok(ShareOutcome::Unsupported),
            Err(e) => Err(e),
        }
    }
}

// ---------------------------------------------------------------------------
// Prefs and clock

const PREF_PREFIX: &str = "knot.";

/// [`Prefs`] in `localStorage` under `knot.<key>`; an in-memory map when
/// storage is unavailable (private mode, sandboxed iframes).
#[derive(Debug, Default)]
pub struct WebPrefs {
    fallback: RefCell<BTreeMap<String, String>>,
}

fn local_storage() -> Option<web_sys::Storage> {
    window().ok()?.local_storage().ok().flatten()
}

impl Prefs for WebPrefs {
    fn get(&self, key: &str) -> Option<String> {
        match local_storage() {
            Some(s) => s.get_item(&format!("{PREF_PREFIX}{key}")).ok().flatten(),
            None => self.fallback.borrow().get(key).cloned(),
        }
    }

    fn set(&self, key: &str, value: &str) -> Result<()> {
        match local_storage() {
            Some(s) => s.set_item(&format!("{PREF_PREFIX}{key}"), value).map_err(js_err),
            None => {
                self.fallback.borrow_mut().insert(key.to_owned(), value.to_owned());
                Ok(())
            }
        }
    }

    fn remove(&self, key: &str) -> Result<()> {
        match local_storage() {
            Some(s) => s.remove_item(&format!("{PREF_PREFIX}{key}")).map_err(js_err),
            None => {
                self.fallback.borrow_mut().remove(key);
                Ok(())
            }
        }
    }
}

/// `Date.now()` and `navigator.language`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WebClock;

impl Clock for WebClock {
    fn now(&self) -> Option<Timestamp> {
        Some(js_sys::Date::now() as Timestamp)
    }

    fn locale(&self) -> String {
        window().ok().and_then(|w| w.navigator().language()).unwrap_or_else(|| "en".to_owned())
    }

    /// `navigator.languages`, most preferred first; `[navigator.language]`
    /// when the list is empty or unavailable.
    fn locales(&self) -> Vec<String> {
        let list: Vec<String> = window()
            .ok()
            .map(|w| w.navigator().languages())
            .map(|a| a.iter().filter_map(|v| v.as_string()).filter(|s| !s.is_empty()).collect())
            .unwrap_or_default();
        if list.is_empty() { vec![self.locale()] } else { list }
    }
}

// ---------------------------------------------------------------------------
// Capabilities and assembly

/// Feature-detects the running browser. Per-call outcomes remain the truth: a
/// permission revocation can still turn a Save into a failure.
pub fn capabilities() -> Capabilities {
    let Ok(w) = window() else {
        return Capabilities {
            save_in_place: false,
            save_as_dialog: false,
            open_dialog: false,
            autosave: false,
            recent_handles: false,
            clipboard_text: false,
            clipboard_svg: false,
            clipboard_png: false,
            clipboard_read: false,
            print_pdf_inline: false,
            print_page: false,
            share_sheet: false,
            offline: false,
            file_association: false,
            drag_drop: false,
        };
    };
    let win: &JsValue = w.as_ref();
    let nav: JsValue = w.navigator().into();
    let cb = get(&nav, "clipboard");
    let fs_save = has(win, "showSaveFilePicker");
    Capabilities {
        save_in_place: fs_save,
        save_as_dialog: fs_save,
        open_dialog: true,
        autosave: has(win, "indexedDB"),
        recent_handles: has(win, "showOpenFilePicker"),
        clipboard_text: has(&cb, "writeText"),
        clipboard_svg: has(&cb, "write") && clipboard_supports("image/svg+xml"),
        clipboard_png: has(&cb, "write") && clipboard_supports("image/png"),
        clipboard_read: has(&cb, "readText"),
        print_pdf_inline: !is_webkit(),
        print_page: true,
        share_sheet: has(&nav, "share"),
        offline: has(&nav, "serviceWorker"),
        file_association: has(win, "launchQueue"),
        drag_drop: true,
    }
}

/// The web [`crate::Platform`].
pub fn detect() -> crate::Platform {
    let prefs: Rc<dyn Prefs> = Rc::new(WebPrefs::default());
    let clock: Rc<dyn Clock> = Rc::new(WebClock);
    let clipboard: Rc<dyn Clipboard> = Rc::new(WebClipboard);
    crate::Platform {
        store: Rc::new(WebStore::new(clock.clone(), Some(prefs.clone()))),
        share: Rc::new(WebShare::new(clipboard.clone())),
        clipboard,
        printer: Rc::new(WebPrinter),
        prefs,
        clock,
        caps: capabilities(),
    }
}
