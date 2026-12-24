//! Offline and update UI: the "Update available — reload"
//! bar appears only while a new worker waits, and Settings states whether
//! the app works offline. The worker itself is exercised in a browser by
//! `tests/e2e/offline.ts`.

use dioxus::prelude::*;
use knotwork_studio::ui::pwa::{Offline, OfflineStatus, PwaCtl, UpdateBar};

#[component]
fn Harness(waiting: bool, offline: Option<Offline>) -> Element {
    use_context_provider(|| PwaCtl { offline: Signal::new(offline), update_waiting: Signal::new(waiting) });
    rsx! {
        UpdateBar {}
        OfflineStatus {}
    }
}

fn render(waiting: bool, offline: Option<Offline>) -> String {
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { waiting, offline });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn update_bar_only_while_a_worker_waits() {
    let html = render(true, None);
    assert!(html.contains("data-testid=\"update-bar\""), "{html}");
    assert!(html.contains("aria-label=\"App update\""), "{html}");
    assert!(html.contains("Update available — reload"), "{html}");
    assert!(html.contains("Not now"), "{html}");
    let html = render(false, None);
    assert!(!html.contains("update-bar"), "{html}");
}

#[test]
fn settings_states_offline_readiness() {
    assert!(
        render(false, Some(Offline::Ready))
            .contains("Offline ready: Knotwork Studio works without a network connection")
    );
    assert!(render(false, Some(Offline::Pending)).contains("Preparing offline use"));
    assert!(render(false, Some(Offline::Unavailable)).contains("Offline use is not available in this browser"));
    // Web dev builds register no worker and show no section.
    assert!(!render(false, None).contains("settings-offline"));
}

#[test]
fn native_app_is_always_offline_ready() {
    #[component]
    fn Native() -> Element {
        let pwa = knotwork_studio::ui::pwa::use_pwa_provider();
        let state = *pwa.offline.read();
        rsx! { "{state:?}" }
    }
    let mut dom = VirtualDom::new(Native);
    dom.rebuild_in_place();
    assert_eq!(dioxus_ssr::render(&dom), "Some(Ready)");
}
