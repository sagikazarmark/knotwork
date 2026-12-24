//! Rules shared by every store implementation.

use crate::types::RecentEntry;

/// Recent-list length.
pub const MAX_RECENT: usize = 20;
/// Autosave slot count.
pub const MAX_SLOTS: usize = 10;
/// Autosave slot size cap in bytes.
pub const MAX_SLOT_BYTES: usize = 20 * 1024 * 1024;

/// Whether two recent entries refer to the same file: same Handle when both
/// have one, same name when neither has.
pub(crate) fn same_recent(a: &RecentEntry, b: &RecentEntry) -> bool {
    match (&a.handle, &b.handle) {
        (Some(x), Some(y)) => x == y,
        (None, None) => a.name == b.name,
        _ => false,
    }
}

/// Moves `entry` to the front, dropping any older entry for the same file and
/// truncating to `cap`.
pub(crate) fn recent_insert(list: &mut Vec<RecentEntry>, entry: RecentEntry, cap: usize) {
    list.retain(|e| !same_recent(e, &entry));
    list.insert(0, entry);
    list.truncate(cap);
}
