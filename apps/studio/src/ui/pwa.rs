//! Offline use and updates.
//!
//! On the web release build, [`use_pwa_provider`] registers `/sw.js` (the
//! worker precaches the build; `public/sw.js`) and listens for a waiting
//! worker. [`UpdateBar`] then offers "Update available — reload": only on
//! that click is the waiting worker told to `skipWaiting`, and the page
//! reloads once it has taken control. Settings shows whether the app is
//! ready to work offline.
//!
//! This and `main.rs` are the only places with a `wasm32` cfg for the PWA:
//! dev builds (`dx serve`, debug assertions on) register nothing, so a stale
//! cache never shadows a rebuilt dev server, and the desktop app is always
//! offline.

use dioxus::prelude::*;

#[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
use super::ctl::use_ctl;
use crate::i18n::t;

/// Whether the app can start without a network connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offline {
    /// The service worker is installing (precaching the build).
    Pending,
    /// The build is precached (web) or the app is native (desktop).
    Ready,
    /// No service worker (unsupported, blocked or failed to register).
    Unavailable,
}

impl Offline {
    /// Message id of the Settings line.
    pub const fn label_id(self) -> &'static str {
        match self {
            Offline::Ready => "settings-offline-ready",
            Offline::Pending => "settings-offline-pending",
            Offline::Unavailable => "settings-offline-unavailable",
        }
    }
}

/// PWA state in context.
#[derive(Clone, Copy)]
pub struct PwaCtl {
    /// `None` where it does not apply (web dev builds).
    pub offline: Signal<Option<Offline>>,
    /// A new build's worker is installed and waiting for consent.
    pub update_waiting: Signal<bool>,
}

/// The PWA state provided by [`use_pwa_provider`].
pub fn use_pwa() -> PwaCtl {
    use_context::<PwaCtl>()
}

/// Registers the worker (web release builds) and provides [`PwaCtl`].
/// Call once, below the [`super::ctl::Ctl`] provider.
pub fn use_pwa_provider() -> PwaCtl {
    let initial = if cfg!(not(target_arch = "wasm32")) {
        Some(Offline::Ready)
    } else if cfg!(debug_assertions) {
        None
    } else {
        Some(Offline::Pending)
    };
    let pwa = use_context_provider(|| PwaCtl { offline: Signal::new(initial), update_waiting: Signal::new(false) });
    #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
    {
        let ctl = use_ctl();
        use_hook(move || {
            spawn(async move {
                let mut offline = pwa.offline;
                let mut waiting = pwa.update_waiting;
                let mut ev = document::eval(REGISTER_JS);
                while let Ok(msg) = ev.recv::<String>().await {
                    match msg.as_str() {
                        "ready" => offline.set(Some(Offline::Ready)),
                        "current" => waiting.set(false),
                        "unavailable" => offline.set(Some(Offline::Unavailable)),
                        "waiting" if !*waiting.peek() => {
                            waiting.set(true);
                            if !ctl.has_document() {
                                continue;
                            }
                            let mut session = ctl.session;
                            let mut s = session.write();
                            let n = s.ui.announcement.0 + 1;
                            s.ui.announcement = (n, t("ui-update-message"));
                        }
                        _ => {}
                    }
                }
            });
        });
    }
    pwa
}

/// Registers `/sw.js` once per page and reports over the eval channel:
/// `ready` (an active worker controls the precache), `waiting` (a newer
/// worker is installed and waits), `unavailable`. `window.__knotSw.accept()`
/// tells the waiting worker to take over; the page reloads on the
/// `controllerchange` that follows (and only then).
pub const REGISTER_JS: &str = r#"
const send = (m) => { try { dioxus.send(m); } catch (_) {} };
if (!('serviceWorker' in navigator) || !window.isSecureContext) { send('unavailable'); return; }
const sw = navigator.serviceWorker;
const state = window.__knotSw || (window.__knotSw = { accepted: false, reg: null,
  build: document.querySelector('meta[name="knot-build"]')?.content });
const announce = () => sw.controller?.postMessage({ type: 'CLIENT_BUILD', build: state.build });
if (!state.init) {
  state.init = true;
  state.accept = function () {
    state.accepted = true;
    const w = state.reg && state.reg.waiting;
    if (w) {
      w.postMessage({ type: 'SKIP_WAITING' });
      // Another tab may win activation before our message arrives.
      setTimeout(() => { if (state.accepted && !state.reg.waiting) location.reload(); }, 3000);
    } else location.reload();
  };
  sw.addEventListener('controllerchange', function () {
    announce();
    if (state.accepted) { state.accepted = false; location.reload(); }
  });
  sw.addEventListener('message', (event) => {
    if (event.source !== sw.controller) return;
    if (event.data?.type === 'BUILD_QUERY') announce();
    if (event.data?.type === 'BUILD_STATUS') {
      send(event.data.ready ? 'ready' : 'unavailable');
      send(event.data.build === state.build && !state.reg?.waiting ? 'current' : 'waiting');
    }
  });
}
let reg;
try { reg = await sw.register('/sw.js', { scope: '/', updateViaCache: 'none' }); }
catch (_) { send('unavailable'); return; }
state.reg = reg;
const check = () => { if (reg.waiting && sw.controller) send('waiting'); };
const track = (w) => { if (w) w.addEventListener('statechange', () => {
  check();
  if (w.state === 'redundant' && !sw.controller) send('unavailable');
}); };
reg.addEventListener('updatefound', () => track(reg.installing));
track(reg.installing);
check();
announce();
sw.ready.then(announce);
setTimeout(() => { if (!sw.controller) send('unavailable'); }, 60000);
// Frozen/legacy tabs without a lease conservatively retain older generations.
const collect = () => { announce(); sw.controller?.postMessage({ type: 'COLLECT' }); };
setInterval(collect, 60000);
window.addEventListener('pageshow', collect);
window.addEventListener('online', () => { collect(); reg.update().catch(() => {}); });
// Long-lived tabs still hear about a new build.
setInterval(() => { reg.update().catch(() => {}); }, 60 * 60 * 1000);
await new Promise(() => {});
"#;

/// Hands control to the waiting worker (the user agreed).
pub const ACCEPT_JS: &str = "if (window.__knotSw && window.__knotSw.accept) window.__knotSw.accept(); return true;";

/// "Update available — reload", over every route.
#[component]
pub fn UpdateBar() -> Element {
    let pwa = use_pwa();
    let mut waiting = pwa.update_waiting;
    if !waiting() {
        return rsx! {};
    }
    rsx! {
        div {
            class: "alert alert-info alert-soft text-sm flex flex-wrap items-center gap-2 fixed inset-x-0 top-2 mx-auto w-fit [max-inline-size:94vw] z-[1000] shadow-lg",
            "data-testid": "update-bar", role: "region", aria_label: t("ui-update-aria"),
            span { {t("ui-update-message")} }
            button {
                r#type: "button",
                class: "btn btn-xs btn-primary",
                onclick: move |_| {
                    let _ = document::eval(ACCEPT_JS);
                },
                {t("ui-update-available")}
            }
            button { r#type: "button", class: "btn btn-xs btn-ghost", onclick: move |_| waiting.set(false), {t("ui-not-now")} }
        }
    }
}

/// The Settings section on offline use.
#[component]
pub fn OfflineStatus() -> Element {
    let pwa = use_pwa();
    let Some(state) = *pwa.offline.read() else {
        return rsx! {};
    };
    let id = state.label_id();
    rsx! {
        section { aria_labelledby: "settings-offline",
            h2 { id: "settings-offline", class: "text-lg font-semibold mt-6 mb-2", {t("settings-section-offline")} }
            p { class: "text-sm text-knot-muted", "data-testid": "offline-status", "data-offline": id, {t(id)} }
        }
    }
}
