//! Appearance persistence and the actual generated browser script. Node runs
//! the script against a small media-query DOM, including queued stale events.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::Write;
use std::process::{Command, Stdio};
use std::rc::Rc;

use dioxus::prelude::*;
use knotwork_platform::{Error, Platform, Prefs};
use knotwork_studio::core::state::Session;
use knotwork_studio::core::ui_prefs::{Appearance, UiPrefs, keys};
use knotwork_studio::i18n::Lang;
use knotwork_studio::ui::ctl::Ctl;
use knotwork_studio::ui::prefs::PrefsCtl;

#[test]
fn document_script_follows_live_media_and_releases_previous_listeners() {
    let script =
        |appearance, high_contrast| UiPrefs { appearance, high_contrast, ..UiPrefs::default() }.document_js(Lang::En);
    let scripts = serde_json::json!({
        "system": script(Appearance::System, false),
        "light": script(Appearance::Light, false),
        "dark": script(Appearance::Dark, false),
        "hc": script(Appearance::Dark, true),
    });
    let harness = r#"
        const assert = require('node:assert/strict');
        for (const api of ['modern', 'legacy', 'absent']) {
            const listeners = new Set();
            const classes = new Set();
            const artwork = Object.freeze({ background: '#fff5e6', ribbon: '#135790' });
            const root = { style: {}, lang: '',
                setAttribute(k, v) { assert.equal(k, 'data-theme'); this.theme = v; },
                classList: { toggle(k, on) { on ? classes.add(k) : classes.delete(k); } }
            };
            global.document = { documentElement: root, artwork };
            const media = { matches: true };
            const add = fn => { assert(!listeners.has(fn)); listeners.add(fn); };
            const remove = fn => { assert(listeners.delete(fn)); };
            if (api === 'modern') {
                media.addEventListener = (event, fn) => { assert.equal(event, 'change'); add(fn); };
                media.removeEventListener = (event, fn) => { assert.equal(event, 'change'); remove(fn); };
            } else {
                media.addListener = add; media.removeListener = remove;
            }
            global.window = api === 'absent' ? {} : { matchMedia(query) {
                assert.equal(query, '(prefers-color-scheme: dark)'); return media;
            } };
            const run = key => assert.equal(new Function(scripts[key])(), true);
            const change = dark => { media.matches = dark; for (const fn of listeners) fn(); };
            run('system');
            assert.equal(root.theme, api === 'absent' ? 'knot-light' : 'knot-dark');
            assert.equal(root.lang, 'en');
            assert.equal(root.style.fontSize, '14px');
            assert.equal(listeners.size, api === 'absent' ? 0 : 1);
            const stale = [...listeners];
            run('system'); // language/scale changes re-run the same root effect
            assert.equal(listeners.size, api === 'absent' ? 0 : 1);
            change(false); assert.equal(root.theme, 'knot-light');
            change(true); assert.equal(root.theme, api === 'absent' ? 'knot-light' : 'knot-dark');
            run('light'); assert.equal(listeners.size, 0);
            change(true); for (const fn of stale) fn();
            assert.equal(root.theme, 'knot-light');
            run('dark'); change(false); assert.equal(root.theme, 'knot-dark');
            run('hc'); change(true); assert.equal(root.theme, 'knot-hc');
            assert.equal(listeners.size, 0);
            run('dark'); assert.equal(root.theme, 'knot-dark');
            run('system'); change(false); assert.equal(root.theme, 'knot-light');
            assert.equal(listeners.size, api === 'absent' ? 0 : 1);
            window.__knotAppearanceCleanup();
            assert.equal(listeners.size, 0);
            assert.deepEqual(document.artwork, { background: '#fff5e6', ribbon: '#135790' });
            assert.equal(classes.size, 0);
        }
    "#;
    let mut child = Command::new("node")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Node is required for the appearance script test (the app's CSS tooling also uses it)");
    write!(child.stdin.take().unwrap(), "const scripts = {scripts};\n{harness}").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

#[derive(Default)]
struct FalliblePrefs {
    values: RefCell<HashMap<String, String>>,
    fail: Cell<bool>,
}

impl Prefs for FalliblePrefs {
    fn get(&self, key: &str) -> Option<String> {
        self.values.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) -> knotwork_platform::Result<()> {
        if self.fail.get() && key == keys::APPEARANCE {
            return Err(Error::Quota);
        }
        self.values.borrow_mut().insert(key.into(), value.into());
        Ok(())
    }

    fn remove(&self, key: &str) -> knotwork_platform::Result<()> {
        if self.fail.get() && key == keys::APPEARANCE {
            return Err(Error::PermissionDenied);
        }
        self.values.borrow_mut().remove(key);
        Ok(())
    }
}

fn root(platform: Option<Platform>) -> Element {
    let prefs = use_context_provider(|| PrefsCtl::load(platform));
    use_context_provider(|| Ctl::new(Session::default()));
    rsx! { span { "{prefs.persistence_failed}" } }
}

#[test]
fn persistence_failures_are_reactive_retryable_and_do_not_change_the_document() {
    let store = Rc::new(FalliblePrefs::default());
    let platform = Platform { prefs: store.clone(), ..Platform::memory() };
    let mut dom = VirtualDom::new_with_props(root, Some(platform));
    dom.rebuild_in_place();
    dom.in_scope(ScopeId::APP, || {
        let prefs = consume_context::<PrefsCtl>();
        let ctl = consume_context::<Ctl>();
        let before = ctl.session.peek().doc.clone();
        store.fail.set(true);
        prefs.update(|p| p.appearance = Appearance::Dark);
        assert!(*prefs.persistence_failed.peek());
        assert_eq!(prefs.prefs.peek().appearance, Appearance::Dark);
        assert_eq!(store.get(keys::APPEARANCE), None);
        assert_eq!(ctl.session.peek().doc, before);
    });
    dom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
    assert!(dioxus_ssr::render(&dom).contains("true"), "Settings can subscribe to the failure");
    dom.in_scope(ScopeId::APP, || {
        let prefs = consume_context::<PrefsCtl>();
        store.fail.set(false);
        prefs.retry_persistence();
        assert!(!*prefs.persistence_failed.peek());
        assert_eq!(UiPrefs::load(|k| store.get(k)), *prefs.prefs.peek());
        // A failing remove is also reported, and resetting still follows the system now.
        store.fail.set(true);
        prefs.update(|p| *p = UiPrefs::default());
        assert!(*prefs.persistence_failed.peek());
        assert_eq!(prefs.prefs.peek().appearance, Appearance::System);
        store.fail.set(false);
        prefs.update(|p| *p = UiPrefs::default()); // unchanged values can retry too
        assert!(!*prefs.persistence_failed.peek());
        assert_eq!(store.get(keys::APPEARANCE), None);
        assert_eq!(UiPrefs::load(|k| store.get(k)), UiPrefs::default());
    });
    dom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
    assert!(dioxus_ssr::render(&dom).contains("false"));
    drop(dom);

    let mut dom = VirtualDom::new_with_props(root, None);
    dom.rebuild_in_place();
    dom.in_scope(ScopeId::APP, || {
        let prefs = consume_context::<PrefsCtl>();
        prefs.update(|p| p.appearance = Appearance::Dark);
        assert!(*prefs.persistence_failed.peek(), "unavailable storage cannot claim persistence");
    });
}

#[test]
fn appearance_messages_are_valid_in_english_and_hungarian() {
    let mut all_ids = Vec::new();
    for text in [include_str!("../locales/en/ux-appearance.ftl"), include_str!("../locales/hu/ux-appearance.ftl")] {
        let resource = fluent_syntax::parser::parse(text).expect("valid appearance messages");
        let ids: Vec<_> = resource
            .body
            .iter()
            .filter_map(|entry| match entry {
                fluent_syntax::ast::Entry::Message(m) => Some(m.id.name),
                _ => None,
            })
            .collect();
        assert_eq!(ids.len(), 7);
        all_ids.push(ids);
    }
    assert_eq!(all_ids[0], all_ids[1]);
}

#[test]
fn dark_theme_text_and_controls_meet_contrast_on_all_surfaces() {
    let css = include_str!("../tailwind.css");
    let dark = css.split("name: \"knot-dark\";").nth(1).unwrap().split('}').next().unwrap();
    assert!(dark.contains("color-scheme: dark;"));
    let tokens: HashMap<_, _> = dark
        .lines()
        .filter_map(|line| {
            let (key, value) = line.trim().split_once(": #")?;
            Some((key, u32::from_str_radix(value.trim_end_matches(';'), 16).unwrap()))
        })
        .collect();
    let luminance = |rgb: u32| {
        [16, 8, 0]
            .into_iter()
            .zip([0.2126, 0.7152, 0.0722])
            .map(|(shift, weight)| {
                let c = f64::from((rgb >> shift) & 255) / 255.0;
                weight * if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
            })
            .sum::<f64>()
    };
    let contrast = |a, b| {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    };
    for surface in ["--color-base-100", "--color-base-200", "--color-base-300", "--knot-accent-bg"] {
        for text in ["--color-base-content", "--knot-fg-muted"] {
            assert!(contrast(tokens[text], tokens[surface]) >= 4.5, "{text} on {surface}");
        }
        for control in ["--knot-control-border", "--knot-focus"] {
            assert!(contrast(tokens[control], tokens[surface]) >= 3.0, "{control} on {surface}");
        }
    }
    for role in ["primary", "secondary", "accent", "neutral", "info", "success", "warning", "error"] {
        assert!(
            contrast(tokens[format!("--color-{role}").as_str()], tokens[format!("--color-{role}-content").as_str()])
                >= 4.5,
            "{role} content"
        );
    }
}
