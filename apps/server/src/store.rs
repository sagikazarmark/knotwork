//! Private Document storage: every Document belongs to one owner
//! and is reachable only through that owner's token or a share link the
//! owner made. The [`Store`] trait has a filesystem backend ([`FsStore`],
//! atomic writes, owner-only permissions) and an in-memory one
//! ([`MemStore`]); others (object storage, a database) implement the same
//! eight calls. There is deliberately no call that lists across owners or
//! enumerates share links globally.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, RwLock};

use serde::{Deserialize, Serialize};

use crate::auth::{random_bytes, sha256_hex};

/// What the owner sees about a stored Document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocMeta {
    /// Id within the owner's space.
    pub id: String,
    /// Size of the stored `.knot`, bytes.
    pub bytes: u64,
    /// SHA-256 of the stored `.knot` (hex; the ETag).
    pub sha256: String,
    /// First stored, Unix seconds.
    pub created_at: u64,
    /// Last replaced, Unix seconds.
    pub updated_at: u64,
    /// The Document's `meta.title`, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// A share link. The token itself is never stored: `id` is its SHA-256.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareRecord {
    /// SHA-256 (hex) of the token; also the id the owner revokes it by.
    pub id: String,
    /// Owner of the Document.
    pub owner: String,
    /// The Document's id.
    pub doc: String,
    /// Created, Unix seconds.
    pub created_at: u64,
    /// Expiry, Unix seconds (`None`: until revoked).
    #[serde(default)]
    pub expires_at: Option<u64>,
}

impl ShareRecord {
    /// True once expired at `now`.
    pub fn expired(&self, now: u64) -> bool {
        self.expires_at.is_some_and(|t| now >= t)
    }
}

/// Per-owner limits.
#[derive(Clone, Copy, Debug)]
pub struct Quota {
    /// Most Documents.
    pub docs: usize,
    /// Most bytes in all.
    pub bytes: u64,
    /// Most live share links per Document.
    pub shares_per_doc: usize,
}

/// A storage failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoreError {
    /// A quota would be exceeded.
    Quota {
        /// `documents`, `bytes` or `shares`.
        what: &'static str,
        /// The limit.
        limit: u64,
    },
    /// The Document does not exist.
    NotFound,
    /// The backend failed (message for the operator's log, never echoed).
    Backend(String),
}

impl From<io::Error> for StoreError {
    fn from(e: io::Error) -> StoreError {
        StoreError::Backend(e.to_string())
    }
}

/// Result of a storage call.
pub type StoreResult<T> = Result<T, StoreError>;

/// Whether a put created or replaced the Document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Put {
    /// New.
    Created(DocMeta),
    /// Replaced.
    Replaced(DocMeta),
}

/// A storage backend. Ids are validated by the caller ([`check_doc_id`],
/// [`crate::auth::check_owner`]); `now` is Unix seconds.
pub trait Store: Send + Sync + 'static {
    /// Stores (or replaces) a Document within the quota.
    fn put_doc(
        &self,
        owner: &str,
        id: &str,
        bytes: &[u8],
        title: Option<String>,
        now: u64,
        q: &Quota,
    ) -> StoreResult<Put>;
    /// A Document and its metadata.
    fn get_doc(&self, owner: &str, id: &str) -> StoreResult<Option<(DocMeta, Vec<u8>)>>;
    /// Deletes a Document and every share link to it; false if absent.
    fn delete_doc(&self, owner: &str, id: &str) -> StoreResult<bool>;
    /// The owner's Documents, by id.
    fn list_docs(&self, owner: &str) -> StoreResult<Vec<DocMeta>>;
    /// Records a share link to an existing Document within the per-Document
    /// limit (expired links do not count).
    fn put_share(&self, rec: &ShareRecord, now: u64, q: &Quota) -> StoreResult<()>;
    /// A share link by id (expired ones too; the caller checks).
    fn get_share(&self, id: &str) -> StoreResult<Option<ShareRecord>>;
    /// The share links of one of the owner's Documents.
    fn list_shares(&self, owner: &str, doc: &str) -> StoreResult<Vec<ShareRecord>>;
    /// Deletes a share link; false if absent.
    fn delete_share(&self, id: &str) -> StoreResult<bool>;
}

/// Document ids: `[a-z0-9][a-z0-9_-]{0,127}` — lower case so they mean the
/// same on case-insensitive filesystems.
pub fn check_doc_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id.bytes().next().is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

/// Share ids: 64 lower-case hex digits.
pub fn check_share_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn check_quota(q: &Quota, docs: &[DocMeta], id: &str, new_bytes: u64) -> StoreResult<()> {
    let old = docs.iter().find(|d| d.id == id);
    if old.is_none() && docs.len() >= q.docs {
        return Err(StoreError::Quota { what: "documents", limit: q.docs as u64 });
    }
    let used: u64 = docs.iter().map(|d| d.bytes).sum::<u64>() - old.map_or(0, |d| d.bytes);
    if used + new_bytes > q.bytes {
        return Err(StoreError::Quota { what: "bytes", limit: q.bytes });
    }
    Ok(())
}

fn new_meta(old: Option<&DocMeta>, id: &str, bytes: &[u8], title: Option<String>, now: u64) -> DocMeta {
    DocMeta {
        id: id.to_owned(),
        bytes: bytes.len() as u64,
        sha256: sha256_hex(bytes),
        created_at: old.map_or(now, |o| o.created_at),
        updated_at: now,
        title,
    }
}

// ---------------------------------------------------------------- memory

/// In-memory storage (tests; a single process that need not persist).
#[derive(Default)]
pub struct MemStore {
    inner: Mutex<MemInner>,
}

#[derive(Default)]
struct MemInner {
    docs: HashMap<String, HashMap<String, (DocMeta, Vec<u8>)>>,
    shares: HashMap<String, ShareRecord>,
}

impl MemStore {
    /// Empty.
    pub fn new() -> MemStore {
        MemStore::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, MemInner> {
        self.inner.lock().unwrap_or_else(|p| p.into_inner())
    }
}

impl Store for MemStore {
    fn put_doc(
        &self,
        owner: &str,
        id: &str,
        bytes: &[u8],
        title: Option<String>,
        now: u64,
        q: &Quota,
    ) -> StoreResult<Put> {
        let mut g = self.lock();
        let docs = g.docs.entry(owner.to_owned()).or_default();
        let metas: Vec<DocMeta> = docs.values().map(|(m, _)| m.clone()).collect();
        check_quota(q, &metas, id, bytes.len() as u64)?;
        let old = docs.get(id).map(|(m, _)| m.clone());
        let meta = new_meta(old.as_ref(), id, bytes, title, now);
        docs.insert(id.to_owned(), (meta.clone(), bytes.to_vec()));
        Ok(if old.is_some() { Put::Replaced(meta) } else { Put::Created(meta) })
    }

    fn get_doc(&self, owner: &str, id: &str) -> StoreResult<Option<(DocMeta, Vec<u8>)>> {
        Ok(self.lock().docs.get(owner).and_then(|d| d.get(id)).cloned())
    }

    fn delete_doc(&self, owner: &str, id: &str) -> StoreResult<bool> {
        let mut g = self.lock();
        let found = g.docs.get_mut(owner).and_then(|d| d.remove(id)).is_some();
        g.shares.retain(|_, s| !(s.owner == owner && s.doc == id));
        Ok(found)
    }

    fn list_docs(&self, owner: &str) -> StoreResult<Vec<DocMeta>> {
        let g = self.lock();
        let mut v: Vec<DocMeta> =
            g.docs.get(owner).map(|d| d.values().map(|(m, _)| m.clone()).collect()).unwrap_or_default();
        v.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(v)
    }

    fn put_share(&self, rec: &ShareRecord, now: u64, q: &Quota) -> StoreResult<()> {
        let mut g = self.lock();
        if !g.docs.get(&rec.owner).is_some_and(|d| d.contains_key(&rec.doc)) {
            return Err(StoreError::NotFound);
        }
        let live = g.shares.values().filter(|s| s.owner == rec.owner && s.doc == rec.doc && !s.expired(now)).count();
        if live >= q.shares_per_doc {
            return Err(StoreError::Quota { what: "shares", limit: q.shares_per_doc as u64 });
        }
        g.shares.insert(rec.id.clone(), rec.clone());
        Ok(())
    }

    fn get_share(&self, id: &str) -> StoreResult<Option<ShareRecord>> {
        Ok(self.lock().shares.get(id).cloned())
    }

    fn list_shares(&self, owner: &str, doc: &str) -> StoreResult<Vec<ShareRecord>> {
        let mut v: Vec<ShareRecord> =
            self.lock().shares.values().filter(|s| s.owner == owner && s.doc == doc).cloned().collect();
        v.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
        Ok(v)
    }

    fn delete_share(&self, id: &str) -> StoreResult<bool> {
        Ok(self.lock().shares.remove(id).is_some())
    }
}

// ------------------------------------------------------------ filesystem

/// Filesystem storage:
///
/// ```text
/// <root>/owners/<owner>/docs/<id>.json             metadata — the commit point
/// <root>/owners/<owner>/blobs/<id>.<sha256>.knot   the Document bytes
/// <root>/shares/<sha256 of token>.json             share links
/// ```
///
/// Every file is written to a temporary name, flushed to disk and renamed
/// into place (then the directory is synced), so a crash leaves either the
/// old or the new version. A Document's bytes go to a content-named blob
/// first and the metadata rename commits it; the old blob is removed after.
/// Directories are created `0700` and files `0600` on Unix.
pub struct FsStore {
    root: PathBuf,
    lock: RwLock<()>,
}

#[cfg(unix)]
fn create_dir(p: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().recursive(true).mode(0o700).create(p)
}

#[cfg(not(unix))]
fn create_dir(p: &Path) -> io::Result<()> {
    fs::create_dir_all(p)
}

fn sync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(d) = fs::File::open(dir) {
        let _ = d.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}

/// Writes `bytes` to `dir/name` atomically (temp file, fsync, rename).
pub fn write_atomic(dir: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    create_dir(dir)?;
    let tmp = dir.join(format!(".tmp-{}", sha256_hex(&random_bytes::<16>())));
    let mut o = fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    let result = (|| {
        let mut f = o.open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, dir.join(name))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result?;
    sync_dir(dir);
    Ok(())
}

fn remove_if_present(p: &Path) -> io::Result<bool> {
    match fs::remove_file(p) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

fn read_if_present(p: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(p) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn json_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let rd = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut out = Vec::new();
    for e in rd {
        let p = e?.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !name.starts_with('.') && name.ends_with(".json") {
            out.push(p);
        }
    }
    out.sort();
    Ok(out)
}

impl FsStore {
    /// Opens (creating) a store at `root`, removing temporary files a crash
    /// left behind.
    pub fn open(root: impl Into<PathBuf>) -> io::Result<FsStore> {
        let root = root.into();
        create_dir(&root.join("owners"))?;
        create_dir(&root.join("shares"))?;
        let s = FsStore { root, lock: RwLock::new(()) };
        s.sweep_temp()?;
        Ok(s)
    }

    fn sweep_temp(&self) -> io::Result<()> {
        let mut dirs = vec![self.root.join("shares")];
        for o in fs::read_dir(self.root.join("owners"))? {
            let o = o?.path();
            dirs.push(o.join("docs"));
            dirs.push(o.join("blobs"));
        }
        for d in dirs {
            let Ok(rd) = fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().starts_with(".tmp-") {
                    let _ = fs::remove_file(e.path());
                }
            }
        }
        Ok(())
    }

    fn owner_dir(&self, owner: &str) -> PathBuf {
        self.root.join("owners").join(owner)
    }

    fn meta_path(&self, owner: &str, id: &str) -> PathBuf {
        self.owner_dir(owner).join("docs").join(format!("{id}.json"))
    }

    fn blob_path(&self, owner: &str, m: &DocMeta) -> PathBuf {
        self.owner_dir(owner).join("blobs").join(format!("{}.{}.knot", m.id, m.sha256))
    }

    fn share_path(&self, id: &str) -> PathBuf {
        self.root.join("shares").join(format!("{id}.json"))
    }

    fn read_meta(&self, owner: &str, id: &str) -> StoreResult<Option<DocMeta>> {
        match read_if_present(&self.meta_path(owner, id))? {
            None => Ok(None),
            Some(b) => serde_json::from_slice(&b).map(Some).map_err(|e| StoreError::Backend(e.to_string())),
        }
    }

    fn metas(&self, owner: &str) -> StoreResult<Vec<DocMeta>> {
        let mut out = Vec::new();
        for p in json_files(&self.owner_dir(owner).join("docs"))? {
            let b = fs::read(&p)?;
            out.push(serde_json::from_slice::<DocMeta>(&b).map_err(|e| StoreError::Backend(e.to_string()))?);
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(out)
    }

    fn shares(&self) -> StoreResult<Vec<ShareRecord>> {
        let mut out = Vec::new();
        for p in json_files(&self.root.join("shares"))? {
            let b = fs::read(&p)?;
            out.push(serde_json::from_slice::<ShareRecord>(&b).map_err(|e| StoreError::Backend(e.to_string()))?);
        }
        Ok(out)
    }

    fn read(&self) -> std::sync::RwLockReadGuard<'_, ()> {
        self.lock.read().unwrap_or_else(|p| p.into_inner())
    }

    fn write(&self) -> std::sync::RwLockWriteGuard<'_, ()> {
        self.lock.write().unwrap_or_else(|p| p.into_inner())
    }
}

fn to_json<T: Serialize>(v: &T) -> StoreResult<Vec<u8>> {
    serde_json::to_vec_pretty(v).map_err(|e| StoreError::Backend(e.to_string()))
}

impl Store for FsStore {
    fn put_doc(
        &self,
        owner: &str,
        id: &str,
        bytes: &[u8],
        title: Option<String>,
        now: u64,
        q: &Quota,
    ) -> StoreResult<Put> {
        let _g = self.write();
        let metas = self.metas(owner)?;
        check_quota(q, &metas, id, bytes.len() as u64)?;
        let old = metas.into_iter().find(|m| m.id == id);
        let meta = new_meta(old.as_ref(), id, bytes, title, now);
        let blob = self.blob_path(owner, &meta);
        let blob_dir = blob.parent().expect("blob path has a parent");
        let blob_name = blob.file_name().and_then(|n| n.to_str()).expect("blob name is UTF-8");
        write_atomic(blob_dir, blob_name, bytes)?;
        write_atomic(&self.owner_dir(owner).join("docs"), &format!("{id}.json"), &to_json(&meta)?)?;
        if let Some(o) = &old
            && o.sha256 != meta.sha256
        {
            remove_if_present(&self.blob_path(owner, o))?;
        }
        Ok(if old.is_some() { Put::Replaced(meta) } else { Put::Created(meta) })
    }

    fn get_doc(&self, owner: &str, id: &str) -> StoreResult<Option<(DocMeta, Vec<u8>)>> {
        let _g = self.read();
        let Some(meta) = self.read_meta(owner, id)? else { return Ok(None) };
        let bytes = fs::read(self.blob_path(owner, &meta))?;
        if sha256_hex(&bytes) != meta.sha256 {
            return Err(StoreError::Backend(format!("stored Document {owner}/{id} fails its checksum")));
        }
        Ok(Some((meta, bytes)))
    }

    fn delete_doc(&self, owner: &str, id: &str) -> StoreResult<bool> {
        let _g = self.write();
        let Some(meta) = self.read_meta(owner, id)? else { return Ok(false) };
        for s in self.shares()? {
            if s.owner == owner && s.doc == id {
                remove_if_present(&self.share_path(&s.id))?;
            }
        }
        remove_if_present(&self.meta_path(owner, id))?;
        sync_dir(&self.owner_dir(owner).join("docs"));
        remove_if_present(&self.blob_path(owner, &meta))?;
        Ok(true)
    }

    fn list_docs(&self, owner: &str) -> StoreResult<Vec<DocMeta>> {
        let _g = self.read();
        self.metas(owner)
    }

    fn put_share(&self, rec: &ShareRecord, now: u64, q: &Quota) -> StoreResult<()> {
        let _g = self.write();
        if self.read_meta(&rec.owner, &rec.doc)?.is_none() {
            return Err(StoreError::NotFound);
        }
        let live =
            self.shares()?.iter().filter(|s| s.owner == rec.owner && s.doc == rec.doc && !s.expired(now)).count();
        if live >= q.shares_per_doc {
            return Err(StoreError::Quota { what: "shares", limit: q.shares_per_doc as u64 });
        }
        write_atomic(&self.root.join("shares"), &format!("{}.json", rec.id), &to_json(rec)?)?;
        Ok(())
    }

    fn get_share(&self, id: &str) -> StoreResult<Option<ShareRecord>> {
        let _g = self.read();
        match read_if_present(&self.share_path(id))? {
            None => Ok(None),
            Some(b) => serde_json::from_slice(&b).map(Some).map_err(|e| StoreError::Backend(e.to_string())),
        }
    }

    fn list_shares(&self, owner: &str, doc: &str) -> StoreResult<Vec<ShareRecord>> {
        let _g = self.read();
        let mut v: Vec<ShareRecord> = self.shares()?.into_iter().filter(|s| s.owner == owner && s.doc == doc).collect();
        v.sort_by(|a, b| (a.created_at, &a.id).cmp(&(b.created_at, &b.id)));
        Ok(v)
    }

    fn delete_share(&self, id: &str) -> StoreResult<bool> {
        let _g = self.write();
        let found = remove_if_present(&self.share_path(id))?;
        sync_dir(&self.root.join("shares"));
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const Q: Quota = Quota { docs: 2, bytes: 100, shares_per_doc: 2 };

    fn share(id: char, owner: &str, doc: &str, expires_at: Option<u64>) -> ShareRecord {
        ShareRecord { id: id.to_string().repeat(64), owner: owner.into(), doc: doc.into(), created_at: 1, expires_at }
    }

    fn exercise(s: &dyn Store) {
        assert!(matches!(s.put_doc("alice", "a", b"{}", None, 10, &Q), Ok(Put::Created(_))));
        let Ok(Put::Replaced(m)) = s.put_doc("alice", "a", b"{ }", Some("T".into()), 20, &Q) else { panic!() };
        assert_eq!((m.created_at, m.updated_at, m.bytes, m.title.as_deref()), (10, 20, 3, Some("T")));
        assert_eq!(s.get_doc("alice", "a").unwrap().unwrap().1, b"{ }");
        // Owners are isolated: same id, other owner.
        assert_eq!(s.get_doc("bob", "a").unwrap(), None);
        assert!(s.list_docs("bob").unwrap().is_empty());
        assert!(!s.delete_doc("bob", "a").unwrap());
        // Quotas: documents and bytes.
        s.put_doc("alice", "b", b"{}", None, 30, &Q).unwrap();
        assert_eq!(
            s.put_doc("alice", "c", b"{}", None, 30, &Q),
            Err(StoreError::Quota { what: "documents", limit: 2 })
        );
        assert_eq!(
            s.put_doc("alice", "b", &[b' '; 98], None, 30, &Q),
            Err(StoreError::Quota { what: "bytes", limit: 100 })
        );
        s.put_doc("alice", "b", &[b' '; 97], None, 30, &Q).unwrap();
        assert_eq!(s.list_docs("alice").unwrap().iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        // Shares: only to existing Documents, limited per Document, expired ones free a slot.
        assert_eq!(s.put_share(&share('1', "alice", "zz", None), 0, &Q), Err(StoreError::NotFound));
        s.put_share(&share('1', "alice", "a", None), 0, &Q).unwrap();
        s.put_share(&share('2', "alice", "a", Some(50)), 0, &Q).unwrap();
        assert!(matches!(s.put_share(&share('3', "alice", "a", None), 0, &Q), Err(StoreError::Quota { .. })));
        s.put_share(&share('3', "alice", "a", None), 60, &Q).unwrap();
        assert_eq!(s.list_shares("alice", "a").unwrap().len(), 3);
        assert!(s.list_shares("bob", "a").unwrap().is_empty());
        assert!(s.delete_share(&"3".repeat(64)).unwrap());
        assert!(!s.delete_share(&"3".repeat(64)).unwrap());
        // Deleting a Document revokes its shares.
        assert!(s.delete_doc("alice", "a").unwrap());
        assert_eq!(s.get_share(&"1".repeat(64)).unwrap(), None);
        assert_eq!(s.get_doc("alice", "a").unwrap(), None);
    }

    #[test]
    fn mem_store() {
        exercise(&MemStore::new());
    }

    #[test]
    fn fs_store() {
        let dir = tempfile::tempdir().unwrap();
        exercise(&FsStore::open(dir.path()).unwrap());
        // Only metadata, blobs and shares are left; replaced blobs are gone.
        let blobs: Vec<_> = fs::read_dir(dir.path().join("owners/alice/blobs")).unwrap().collect();
        assert_eq!(blobs.len(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode(&dir.path().join("owners/alice")), 0o700);
            assert_eq!(mode(&dir.path().join("owners/alice/docs/b.json")), 0o600);
        }
        // Stale temporary files are swept on open; a corrupted blob is an error, not bad data.
        fs::write(dir.path().join("shares/.tmp-x"), b"").unwrap();
        let s = FsStore::open(dir.path()).unwrap();
        assert!(!dir.path().join("shares/.tmp-x").exists());
        let m = s.list_docs("alice").unwrap().remove(0);
        fs::write(s.blob_path("alice", &m), b"tampered").unwrap();
        assert!(matches!(s.get_doc("alice", "b"), Err(StoreError::Backend(_))));
    }

    #[test]
    fn ids() {
        for ok in ["a", "my-knot_2", "0"] {
            assert!(check_doc_id(ok), "{ok}");
        }
        for bad in ["", "A", "-a", "a/b", "..", "a.b", "é", &"a".repeat(129)] {
            assert!(!check_doc_id(bad), "{bad}");
        }
        assert!(check_share_id(&"0f".repeat(32)));
        assert!(!check_share_id(&"0F".repeat(32)));
    }
}
