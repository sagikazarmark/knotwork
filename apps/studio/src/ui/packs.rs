//! Pattern packs in the UI: the [`PacksCtl`] context (bundled
//! pack plus user packs, their messages merged into the Fluent bundles) and
//! the pack manager (`ui::pack_manager`). A pack
//! comes in as one `.knotpack` (a zipped pack folder) through the platform's
//! file picker, because a web page cannot pick a folder portably; packs stay
//! on this device — Knotwork Studio has no gallery and fetches nothing.

use std::rc::Rc;

use dioxus::prelude::*;
use knotwork_platform::{FileFilter, Platform};

use crate::core::packs::{PackPreview, PackSet, USER_PACKS_PREF, import_knotpack, preview_knotpack};
use crate::i18n;

/// The platform picker filter of `.knotpack` files.
pub const KNOTPACK_FILTER: FileFilter = FileFilter {
    label: "Knotwork pattern pack",
    extensions: &["knotpack", "zip"],
    mimes: &["application/zip", "application/x-zip-compressed"],
};

/// The loaded packs, provided as context at the root.
#[derive(Clone, Copy)]
pub struct PacksCtl {
    /// Bundled + user packs.
    pub set: Signal<Rc<PackSet>>,
    platform: CopyValue<Platform>,
    /// Last persistence failure; installed content remains usable this session.
    pub storage_error: Signal<Option<String>>,
}

impl PacksCtl {
    /// Loads the bundled pack and the stored user packs,
    /// and installs their messages. Call once, at the root.
    pub fn load(platform: Platform) -> PacksCtl {
        let stored = platform.prefs.get(USER_PACKS_PREF);
        let (set, _skipped) = PackSet::from_stored(stored.as_deref());
        i18n::set_pack_messages(&set.message_sources());
        crate::core::packs::install_glyphs(&set);
        PacksCtl {
            set: Signal::new(Rc::new(set)),
            platform: CopyValue::new(platform),
            storage_error: Signal::new(None),
        }
    }

    fn replace(&self, next: PackSet) {
        i18n::set_pack_messages(&next.message_sources());
        crate::core::packs::install_glyphs(&next);
        let mut storage_error = self.storage_error;
        storage_error.set(None);
        if let Err(error) = self.platform.peek().prefs.set(USER_PACKS_PREF, &next.stored_value()) {
            storage_error.set(crate::core::doc_io::platform_error(&error));
        }
        let mut s = self.set;
        s.set(Rc::new(next));
        *super::prefs::I18N_EPOCH.write() += 1;
    }

    /// Adds a `.knotpack` without asking (it must be installable); returns
    /// the pack's name, or why it was refused.
    pub fn import(&self, bytes: &[u8]) -> Result<String, String> {
        let current = self.set.peek().clone();
        let u = import_knotpack(bytes, &current).map_err(|e| e.to_string())?;
        let name = u.pack.manifest.name.clone();
        self.replace(current.with_user(u));
        Ok(name)
    }

    /// What importing `bytes` would do (the report shown before installing).
    pub fn preview(&self, bytes: &[u8]) -> Result<PackPreview, String> {
        preview_knotpack(bytes, &self.set.peek()).map_err(|e| e.to_string())
    }

    /// Installs a previewed pack (when installable); returns its name.
    pub fn install(&self, preview: &PackPreview) -> Option<String> {
        if !preview.installable() {
            return None;
        }
        let next = self.set.peek().with_user(preview.user.clone());
        self.replace(next);
        Some(preview.user.pack.manifest.name.clone())
    }

    /// Switches a user pack on or off.
    pub fn set_enabled(&self, id: &str, enabled: bool) {
        let next = self.set.peek().with_enabled(id, enabled);
        self.replace(next);
    }

    /// Removes a user pack.
    pub fn remove(&self, id: &str) {
        let next = self.set.peek().without_user(id);
        self.replace(next);
    }
}

/// The packs from context.
pub fn use_packs() -> PacksCtl {
    use_context::<PacksCtl>()
}
