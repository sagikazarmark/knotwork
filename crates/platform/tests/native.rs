//! Native-specific behaviour: atomic writes, persistence across instances,
//! recent and autosave files, prefs, printing, sharing, capabilities.
#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::path::Path;
use std::rc::Rc;

use knotwork_platform::contract::DialogScript;
use knotwork_platform::memory::{ClipContent, ManualClock, MemoryClipboard, MemoryPrefs};
use knotwork_platform::native::{
    self, NativeDirs, NativePrefs, NativePrinter, NativeShare, NativeStore, ScriptedDialogs, launch_file_from_args,
    path_handle, png_to_rgba, write_atomic,
};
use knotwork_platform::{
    DocumentStore, Error, KNOT_FILTER, LaunchFile, OpenHint, Prefs, PrintOutcome, Printer, SaveOutcome, Share,
    ShareOutcome, SlotId, pref_keys,
};
use pollster::block_on;
use tempfile::TempDir;

fn temps(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.contains(".tmp-"))
        .collect()
}

struct Fixture {
    tmp: TempDir,
    dialogs: Rc<ScriptedDialogs>,
}

impl Fixture {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let dialogs = Rc::new(ScriptedDialogs::new(tmp.path().join("Designs")));
        Fixture { tmp, dialogs }
    }

    fn store(&self) -> NativeStore {
        NativeStore::new(self.tmp.path().join("data"), self.dialogs.clone())
            .with_clock(Rc::new(ManualClock::new(1_000, 10)))
    }

    fn file(&self, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let dir = self.dialogs.dir();
        fs::create_dir_all(dir).unwrap();
        let p = dir.join(name);
        fs::write(&p, bytes).unwrap();
        p
    }
}

#[test]
fn atomic_write_replaces_and_leaves_no_temp() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path().join("lid.knot");
    write_atomic(&p, b"one").unwrap();
    write_atomic(&p, b"two").unwrap();
    assert_eq!(fs::read(&p).unwrap(), b"two");
    assert!(temps(tmp.path()).is_empty());
}

#[test]
fn atomic_write_onto_a_directory_fails_cleanly() {
    let tmp = tempfile::tempdir().unwrap();
    let target = tmp.path().join("lid.knot");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("inside"), b"keep").unwrap();
    assert!(write_atomic(&target, b"x").is_err());
    assert!(target.is_dir());
    assert_eq!(fs::read(target.join("inside")).unwrap(), b"keep");
    assert!(temps(tmp.path()).is_empty(), "temp removed after the failed rename");
}

#[cfg(unix)]
#[test]
fn atomic_write_keeps_permissions_and_refuses_read_only() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path().join("lid.knot");
    fs::write(&p, b"v1").unwrap();
    fs::set_permissions(&p, fs::Permissions::from_mode(0o640)).unwrap();
    write_atomic(&p, b"v2").unwrap();
    assert_eq!(fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o640);

    fs::set_permissions(&p, fs::Permissions::from_mode(0o440)).unwrap();
    let e = write_atomic(&p, b"v3").unwrap_err();
    assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied);
    assert_eq!(fs::read(&p).unwrap(), b"v2");
}

#[cfg(unix)]
#[test]
fn save_into_read_only_dir_reports_error_and_keeps_original() {
    use std::os::unix::fs::PermissionsExt;
    let fx = Fixture::new();
    let store = fx.store();
    let p = fx.file("lid.knot", b"original");
    let handle = path_handle(&p);
    let dir = p.parent().unwrap().to_path_buf();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
    let r = block_on(store.save(&handle, b"new"));
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    if r.is_ok() {
        // Running as root: directory permissions are not enforced.
        return;
    }
    assert_eq!(r, Err(Error::PermissionDenied));
    assert_eq!(fs::read(&p).unwrap(), b"original");
    assert!(temps(&dir).is_empty());
}

#[cfg(unix)]
#[test]
fn atomic_write_through_symlink() {
    let tmp = tempfile::tempdir().unwrap();
    let real = tmp.path().join("real.knot");
    let link = tmp.path().join("link.knot");
    fs::write(&real, b"a").unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    write_atomic(&link, b"b").unwrap();
    assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_eq!(fs::read(&real).unwrap(), b"b");
}

#[test]
fn recent_persists_orders_caps_and_marks_missing() {
    let fx = Fixture::new();
    let store = fx.store();
    for i in 0..23 {
        fx.dialogs.pick(&format!("d{i:02}.knot"), b"{}");
        block_on(store.open(OpenHint::Dialog { filter: KNOT_FILTER })).unwrap().unwrap();
    }
    let again = fx.store();
    let recent = block_on(again.recent()).unwrap();
    assert_eq!(recent.len(), 20);
    assert_eq!(recent[0].name, "d22.knot");
    assert_eq!(recent[19].name, "d03.knot");
    assert!(recent.windows(2).all(|w| w[0].last_opened > w[1].last_opened));
    assert!(recent[0].location_hint.as_deref().unwrap().ends_with("Designs"));

    fs::remove_file(fx.dialogs.dir().join("d22.knot")).unwrap();
    let recent = block_on(again.recent()).unwrap();
    assert!(recent[0].missing, "deleted files are kept but marked missing");
    assert!(!recent[1].missing);
    let r = block_on(again.open(OpenHint::Recent(recent[0].clone())));
    assert!(matches!(r, Err(Error::NotFound(_))), "{r:?}");

    let json: serde_json::Value =
        serde_json::from_slice(&fs::read(fx.tmp.path().join("data/recent.json")).unwrap()).unwrap();
    let first = &json.as_array().unwrap()[0];
    assert_eq!(first["name"], "d22.knot");
    assert!(first["path"].as_str().unwrap().ends_with("d22.knot"));
    assert!(first["last_opened"].is_u64());

    block_on(again.forget_recent(None)).unwrap();
    assert!(block_on(fx.store().recent()).unwrap().is_empty());
}

#[test]
fn recent_can_be_disabled() {
    let fx = Fixture::new();
    let prefs = Rc::new(MemoryPrefs::default());
    prefs.set(pref_keys::RECENT_ENABLED, "false").unwrap();
    let store = fx.store().with_prefs(prefs);
    fx.dialogs.pick("secret.knot", b"{}");
    block_on(store.open(OpenHint::Dialog { filter: KNOT_FILTER })).unwrap().unwrap();
    assert!(block_on(store.recent()).unwrap().is_empty());
    assert!(!fx.tmp.path().join("data/recent.json").exists(), "nothing written");
}

#[test]
fn recent_write_failure_does_not_fail_open() {
    let fx = Fixture::new();
    // The data "dir" is a file: recent.json cannot be written.
    fs::write(fx.tmp.path().join("blocked"), b"").unwrap();
    let store = NativeStore::new(fx.tmp.path().join("blocked"), fx.dialogs.clone());
    fx.dialogs.pick("lid.knot", b"{}");
    let opened = block_on(store.open(OpenHint::Dialog { filter: KNOT_FILTER })).unwrap().unwrap();
    assert_eq!(opened.bytes, b"{}");
    assert!(block_on(store.recent()).unwrap().is_empty());
    assert!(block_on(store.autosave(SlotId::new("a"), b"x", None, "a.knot")).is_err(), "autosave does report");
}

#[test]
fn corrupt_files_are_ignored() {
    let fx = Fixture::new();
    fs::create_dir_all(fx.tmp.path().join("data/recovery")).unwrap();
    fs::write(fx.tmp.path().join("data/recent.json"), b"not json").unwrap();
    fs::write(fx.tmp.path().join("data/recovery/index.json"), b"[[[").unwrap();
    let store = fx.store();
    assert!(block_on(store.recent()).unwrap().is_empty());
    assert!(block_on(store.list_recoverable()).unwrap().is_empty());
    block_on(store.autosave(SlotId::new("a"), b"x", None, "a.knot")).unwrap();
    assert_eq!(block_on(store.list_recoverable()).unwrap().len(), 1);
}

#[test]
fn autosave_persists_evicts_and_keeps_origin() {
    let fx = Fixture::new();
    let store = fx.store();
    let origin = path_handle(fx.file("lid.knot", b"{}"));
    block_on(store.autosave(SlotId::new("doc/with:odd id"), b"v1", Some(&origin), "lid.knot")).unwrap();
    for i in 0..10 {
        block_on(store.autosave(SlotId::new(format!("s{i}")), b"x", None, "n.knot")).unwrap();
    }
    let again = fx.store();
    let list = block_on(again.list_recoverable()).unwrap();
    assert_eq!(list.len(), 10);
    assert_eq!(list[0].slot, SlotId::new("s9"));
    assert!(block_on(again.recover(SlotId::new("doc/with:odd id"))).unwrap().is_none(), "oldest evicted");
    let files: Vec<_> = fs::read_dir(fx.tmp.path().join("data/recovery")).unwrap().flatten().collect();
    assert_eq!(files.len(), 11, "10 slot files + index.json; the evicted file is deleted");
    assert!(temps(&fx.tmp.path().join("data/recovery")).is_empty());

    block_on(again.autosave(SlotId::new("doc/with:odd id"), b"v2", Some(&origin), "lid.knot")).unwrap();
    let r = block_on(fx.store().recover(SlotId::new("doc/with:odd id"))).unwrap().unwrap();
    assert_eq!(r.bytes, b"v2");
    assert_eq!(r.origin.as_ref(), Some(&origin));
    assert!(r.origin.unwrap().can_save_in_place());
    assert!(r.saved_at.is_some());
    assert!(fx.tmp.path().join("data/recovery/doc.2fwith.3aodd.20id.knot").is_file());
}

#[test]
fn launch_and_drop_paths_save_in_place() {
    let fx = Fixture::new();
    let store = fx.store();
    let p = fx.file("lid.knot", b"v1");
    let launch =
        launch_file_from_args(["knotwork-studio".into(), "--flag".into(), p.clone().into_os_string()]).unwrap();
    let opened = block_on(store.open(OpenHint::Launch(launch))).unwrap().unwrap();
    let h = opened.handle.unwrap();
    assert!(h.can_save_in_place());
    assert_eq!(h.path(), Some(p.as_path()));
    assert_eq!(block_on(store.save(&h, b"v2")).unwrap(), SaveOutcome::InPlace(h.clone()));
    assert_eq!(fs::read(&p).unwrap(), b"v2");
    assert_eq!(block_on(store.recent()).unwrap()[0].name, "lid.knot");
    assert!(launch_file_from_args(["knotwork-studio".into(), "missing.knot".into()]).is_none());

    let r = block_on(store.open(OpenHint::Launch(LaunchFile::path(fx.tmp.path().join("nope.knot")))));
    assert!(matches!(r, Err(Error::NotFound(_))));
}

#[test]
fn prefs_persist_across_instances() {
    let tmp = tempfile::tempdir().unwrap();
    let a = NativePrefs::open(tmp.path().join("config"));
    a.set("units", "mm").unwrap();
    a.set("decimal", ",").unwrap();
    a.remove("decimal").unwrap();
    let b = NativePrefs::open(tmp.path().join("config"));
    assert_eq!(b.get("units").as_deref(), Some("mm"));
    assert_eq!(b.get("decimal"), None);
    let json: serde_json::Value = serde_json::from_slice(&fs::read(b.path()).unwrap()).unwrap();
    assert_eq!(json, serde_json::json!({ "units": "mm" }));
    assert!(temps(&tmp.path().join("config")).is_empty());
}

#[test]
fn printer_writes_temp_pdf_and_opens_viewer() {
    let tmp = tempfile::tempdir().unwrap();
    let opened = Rc::new(std::cell::RefCell::new(Vec::new()));
    let log = opened.clone();
    let printer = NativePrinter::new(tmp.path(), move |p| {
        log.borrow_mut().push(p.to_path_buf());
        Ok(())
    });
    assert_eq!(block_on(printer.print_pdf(b"%PDF-1.7", "lid")).unwrap(), PrintOutcome::OpenedViewer);
    let path = opened.borrow()[0].clone();
    assert!(path.file_name().unwrap().to_string_lossy().starts_with("knot-print-"));
    assert_eq!(fs::read(&path).unwrap(), b"%PDF-1.7");
    assert_eq!(block_on(printer.print_current_page()).unwrap(), PrintOutcome::Unsupported);
    fs::write(tmp.path().join("unrelated.pdf"), b"").unwrap();
    assert_eq!(printer.cleanup(), 1);
    assert!(!path.exists());
    assert!(tmp.path().join("unrelated.pdf").exists());
}

#[test]
fn share_url_and_copy() {
    let prefs = Rc::new(MemoryPrefs::default());
    let clipboard = Rc::new(MemoryClipboard::default());
    let share = NativeShare::new(prefs.clone(), clipboard.clone());
    assert_eq!(share.url("K10203000093"), "https://studio.knotwork.cc/#k=K10203000093");
    prefs.set(pref_keys::SHARE_BASE_URL, "https://example.org/knot/").unwrap();
    let url = share.url("K10203000093");
    assert_eq!(url, "https://example.org/knot/#k=K10203000093");
    assert_eq!(knotwork_format::compact::from_url(&url), Some("K10203000093"));
    assert_eq!(block_on(share.share("Plait", "My plait", &url)).unwrap(), ShareOutcome::Copied);
    assert_eq!(clipboard.content(), Some(ClipContent::Text(url)));
}

#[test]
fn png_decodes_to_rgba() {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, 2, 1);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().unwrap();
        w.write_image_data(&[255, 0, 0, 0, 0, 255]).unwrap();
    }
    let (w, h, rgba) = png_to_rgba(&out).unwrap();
    assert_eq!((w, h), (2, 1));
    assert_eq!(rgba, [255, 0, 0, 255, 0, 0, 255, 255]);
    assert!(png_to_rgba(b"nope").is_err());
}

#[test]
fn capabilities_and_dirs() {
    let c = native::CAPABILITIES;
    assert!(c.save_in_place && c.save_as_dialog && c.open_dialog && c.autosave && c.recent_handles);
    assert!(c.clipboard_text && c.clipboard_png && c.clipboard_read && !c.clipboard_svg);
    assert!(!c.print_pdf_inline && !c.print_page && !c.share_sheet);
    assert!(c.offline && c.file_association && c.drag_drop);
    let d = NativeDirs::rooted("/r");
    assert_eq!(d.data, Path::new("/r/data"));
    assert_eq!(d.config, Path::new("/r/config"));
    let tmp = tempfile::tempdir().unwrap();
    let p = native::platform(&NativeDirs::rooted(tmp.path()), Rc::new(ScriptedDialogs::new(tmp.path())));
    assert_eq!(p.caps, c);
    assert!(p.clock.now().unwrap() > 1_600_000_000_000);
    assert!(!p.clock.locale().is_empty());
    assert_eq!(p.share.url("K1"), "https://studio.knotwork.cc/#k=K1");
}
