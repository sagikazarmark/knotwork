//! App preferences in context and the language-change wiring of
//! Switching language, decimal separator or units bumps
//! [`I18N_EPOCH`], which every component that rendered a string subscribed
//! to through the i18n observer, so the whole UI re-renders without a reload.

use dioxus::core::ReactiveContext;
use dioxus::prelude::*;
use knotwork_platform::Platform;

use crate::core::ui_prefs::UiPrefs;
use crate::i18n::{self, Lang};

/// Bumped on every change of language, decimal separator or units.
pub static I18N_EPOCH: GlobalSignal<u64> = Signal::global(|| 0);

/// Subscribes the running component or memo to i18n changes (installed as
/// the [`i18n::set_observer`] hook; a no-op outside a reactive scope).
pub fn subscribe() {
    if ReactiveContext::current().is_some() {
        let _ = I18N_EPOCH.read();
    }
}

/// The preferences controller, provided as context at the root.
#[derive(Clone, Copy)]
pub struct PrefsCtl {
    /// The current preferences.
    pub prefs: Signal<UiPrefs>,
    /// A failed or unavailable persistence attempt. Changes still apply to
    /// this session; Settings offers a retry rather than claiming they were kept.
    pub persistence_failed: Signal<bool>,
    platform: CopyValue<Option<Platform>>,
    locales: CopyValue<Vec<String>>,
}

impl PrefsCtl {
    /// Loads the prefs (Prefs → platform locale), applies them to the i18n
    /// state and installs the observer. Call once, at the root, before any
    /// string is rendered.
    pub fn load(platform: Option<Platform>) -> PrefsCtl {
        i18n::set_observer(subscribe);
        let locales = platform.as_ref().map(|p| p.clock.locales()).unwrap_or_default();
        let prefs = platform.as_ref().map_or_else(UiPrefs::default, |p| UiPrefs::load(|k| p.prefs.get(k)));
        prefs.apply(&locales);
        PrefsCtl {
            prefs: Signal::new(prefs),
            persistence_failed: Signal::new(false),
            platform: CopyValue::new(platform),
            locales: CopyValue::new(locales),
        }
    }

    /// The language in effect.
    pub fn lang(&self) -> Lang {
        self.prefs.read().effective_lang(&self.locales.read())
    }

    /// Persists every key so a retry also repairs any partially written set.
    fn persist(&self, prefs: &UiPrefs) {
        let failed = if let Some(p) = self.platform.peek().as_ref() {
            let mut failed = false;
            for (k, v) in prefs.entries() {
                let result = match v {
                    Some(v) => p.prefs.set(k, &v),
                    None => p.prefs.remove(k),
                };
                failed |= result.is_err();
            }
            failed
        } else {
            true
        };
        let mut status = self.persistence_failed;
        status.set(failed);
    }

    /// Retries storing the current preferences without changing their values.
    pub fn retry_persistence(&self) {
        self.persist(&self.prefs.peek());
    }

    /// Changes the prefs: applies immediately, reports persistence failures,
    /// and re-renders. A later successful write clears the failure.
    pub fn update(&self, f: impl FnOnce(&mut UiPrefs)) {
        let mut sig = self.prefs;
        let next = {
            let mut p = sig.peek().clone();
            f(&mut p);
            p
        };
        if next == *sig.peek() {
            if *self.persistence_failed.peek() {
                self.persist(&next);
            }
            return;
        }
        next.apply(&self.locales.peek());
        self.persist(&next);
        sig.set(next);
        *I18N_EPOCH.write() += 1;
    }
}

/// The preferences controller from context.
pub fn use_prefs() -> PrefsCtl {
    use_context::<PrefsCtl>()
}
