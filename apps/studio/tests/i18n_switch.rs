//! Draft language preferences keep the UI in a reviewed language. No platform
//! here, so nothing is persisted.

use dioxus::prelude::*;
use knotwork_studio::i18n::{Lang, t};
use knotwork_studio::ui::prefs::PrefsCtl;

#[component]
fn Label() -> Element {
    // A memoised child: it re-renders only because `t` subscribed it.
    rsx! { span { id: "label", {t("tool-break")} " · " {knotwork_studio::t!("status-strands", n = 3)} " · " {knotwork_studio::i18n::num(1234.5, 1)} }
    }
}

#[component]
fn Root() -> Element {
    use_context_provider(|| PrefsCtl::load(None));
    rsx! { Label {} knotwork_studio::ui::settings::LanguagePicker { id: "test-lang" } }
}

#[test]
fn draft_language_preference_keeps_english() {
    let mut dom = VirtualDom::new(Root);
    dom.rebuild_in_place();
    let before = dioxus_ssr::render(&dom);
    assert!(before.contains("Break · 3 Strands · 1,234.5"), "{before}");
    assert!(before.contains(">English</option>"), "{before}");
    for lang in Lang::ALL.into_iter().filter(|l| l.is_draft()) {
        assert!(!before.contains(lang.endonym()), "draft language {} is hidden", lang.tag());
    }
    dom.in_scope(ScopeId::APP, || consume_context::<PrefsCtl>().update(|p| p.lang = Some(Lang::Hu)));
    dom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
    let after = dioxus_ssr::render(&dom);
    assert!(after.contains("Break · 3 Strands · 1,234.5"), "{after}");
}
