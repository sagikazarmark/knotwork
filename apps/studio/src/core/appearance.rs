//! Appearance actions (Style panel, View switcher): the
//! `Action::Appearance` variant's payload and its reducer on [`Session`].

use knotwork_format::ViewKind as DocViewKind;

use super::derive::{ViewChoice, ViewKind, ViewOpts};
use super::quantity::NumLocale;
use super::state::Session;
use super::style_edit::StyleEdit;
use crate::i18n::{t, tf};

/// What the Style panel and View switcher dispatch.
#[derive(Clone, Debug, PartialEq)]
pub enum AppearanceAction {
    /// A Style edit (one undo entry, coalesced per field), with the locale
    /// its history label is written in.
    Style(StyleEdit, NumLocale),
    /// Choose a View (navigation, not an undo entry); recorded in the
    /// Document's View settings.
    View(ViewKind),
    /// Change the Views' options (not an undo entry).
    ViewOpts(ViewOpts),
}

fn doc_kind(k: ViewKind) -> DocViewKind {
    match k {
        ViewKind::Finished => DocViewKind::Finished,
        ViewKind::Skeleton => DocViewKind::Skeleton,
        ViewKind::Construction => DocViewKind::Construction,
        ViewKind::XRay => DocViewKind::Xray,
    }
}

/// The View recorded in a Document, if it is one the editor offers.
pub fn view_of_document(doc: &knotwork_format::Document) -> Option<ViewKind> {
    match doc.view.kind {
        DocViewKind::Finished => Some(ViewKind::Finished),
        DocViewKind::Skeleton => Some(ViewKind::Skeleton),
        DocViewKind::Construction => Some(ViewKind::Construction),
        DocViewKind::Xray => Some(ViewKind::XRay),
        _ => None,
    }
}

/// Restore the View and its options. Unknown extension keys remain untouched.
pub fn view_choice_of_document(doc: &knotwork_format::Document) -> ViewChoice {
    let mut opts = ViewOpts::DEFAULT;
    if let Some(v) = doc.view.ext.get("options") {
        opts.skeleton_break = v["skeleton_break"].as_bool().unwrap_or(opts.skeleton_break);
        opts.skeleton_width_um = v["skeleton_width_um"]
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .filter(|n| *n > 0)
            .unwrap_or(opts.skeleton_width_um);
        opts.xray_dashed = v["xray_dashed"].as_bool().unwrap_or(opts.xray_dashed);
        opts.xray_translucent_pct =
            v["xray_translucent_pct"].as_u64().and_then(|n| u8::try_from(n).ok()).filter(|n| *n <= 100);
    }
    ViewChoice { kind: view_of_document(doc).unwrap_or_default(), opts }
}

impl Session {
    /// Performs an appearance action. Returns true when the Document's
    /// Design or Style changed.
    pub fn appearance(&mut self, a: AppearanceAction, now_ms: f64) -> bool {
        match a {
            AppearanceAction::Style(edit, loc) => self.edit_style(edit, loc, now_ms),
            AppearanceAction::View(kind) => {
                self.editor.view.kind = kind;
                self.doc.document.view.kind = doc_kind(kind);
                let msg = tf("a11y-view", &[("view", t(self.editor.view.label_id()).into())]);
                self.ui.announcement = (self.ui.announcement.0 + 1, msg);
                false
            }
            AppearanceAction::ViewOpts(o) => {
                self.editor.view.opts = o;
                let value =
                    self.doc.document.view.ext.entry("options".to_owned()).or_insert_with(|| serde_json::json!({}));
                if !value.is_object() {
                    *value = serde_json::json!({});
                }
                let values = value.as_object_mut().unwrap();
                let defaults = ViewOpts::DEFAULT;
                for (key, val, default) in [
                    ("skeleton_break", serde_json::json!(o.skeleton_break), serde_json::json!(defaults.skeleton_break)),
                    (
                        "skeleton_width_um",
                        serde_json::json!(o.skeleton_width_um),
                        serde_json::json!(defaults.skeleton_width_um),
                    ),
                    ("xray_dashed", serde_json::json!(o.xray_dashed), serde_json::json!(defaults.xray_dashed)),
                    ("xray_translucent_pct", serde_json::json!(o.xray_translucent_pct), serde_json::Value::Null),
                ] {
                    if val == default {
                        values.remove(key);
                    } else {
                        values.insert(key.to_owned(), val);
                    }
                }
                if values.is_empty() {
                    self.doc.document.view.ext.remove("options");
                }
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::derive::{Derived, ViewChoice};
    use crate::core::state::Action;

    #[test]
    fn view_switch_keeps_options_and_is_not_an_undo_entry() {
        let mut s = Session::default();
        let o = ViewOpts {
            skeleton_break: false,
            skeleton_width_um: 800,
            xray_dashed: false,
            xray_translucent_pct: Some(35),
        };
        s.appearance(AppearanceAction::ViewOpts(o), 0.0);
        s.appearance(AppearanceAction::View(ViewKind::Skeleton), 0.0);
        assert_eq!(s.editor.view, ViewChoice { kind: ViewKind::Skeleton, opts: o });
        assert_eq!(view_of_document(&s.doc.document), Some(ViewKind::Skeleton));
        // Keys 1–4 switch the View and keep the options.
        s.act(Action::SetView(ViewChoice::XRay), None, 0.0);
        assert_eq!(s.editor.view.opts, o);
        assert_eq!(s.editor.view.kind, ViewKind::XRay);
        assert!(s.history.entries().is_empty());
        assert!(s.ui.announcement.1.starts_with("View: "));
    }

    #[test]
    fn every_view_and_option_lists() {
        let s = Session::default();
        for kind in ViewKind::ALL {
            for opts in [
                ViewOpts::DEFAULT,
                ViewOpts {
                    skeleton_break: false,
                    skeleton_width_um: 1000,
                    xray_dashed: true,
                    xray_translucent_pct: Some(50),
                },
            ] {
                let mut d = Derived::default();
                d.derive_sync(&s.doc, ViewChoice { kind, opts });
                let l = d.lists.as_deref().expect("lists");
                assert_eq!(l.shown.kind, kind, "{kind:?} does not fall back");
                assert!(!l.main.list.is_empty());
                if kind.forces_true() {
                    assert_eq!(l.main.list.header().mode, knotwork_render::DrawMode::True, "{kind:?}");
                }
            }
        }
    }
}
