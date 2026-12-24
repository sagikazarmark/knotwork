//! Editor layers: the four things the canvas
//! stacks — the reference **Underlay** at the bottom, the **Knot** (the
//! DisplayList), the **Construction** overlay (cell lines, Break bars, Pivot
//! dots, Edge-state glyphs) and the **Guides** on top — each with a visible
//! and a locked flag. They are editor settings (not undo entries), stored in
//! the Document's `editor` block like the guides so a reopened file shows
//! the same canvas, and they never change the Knot or any export.
//!
//! Locking the Knot refuses every editing tool (with a notice); locking the
//! Underlay removes its handles; locking the Guides stops them being dragged
//! or removed. The Construction overlay cannot be edited, so it has no lock.
//! "Layer" here is never a View (CONTEXT.md: Views are ways of drawing).

use knotwork_format::Document;
use serde_json::{Map, Value};

/// The key in the Document's `editor` block.
pub const EDITOR_KEY: &str = "layers";

/// One of the editor's layers, bottom to top.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LayerId {
    /// The reference image.
    Underlay,
    /// The knot itself.
    Knot,
    /// Construction marks drawn over the knot.
    Construction,
    /// Guides.
    Guides,
}

impl LayerId {
    /// Bottom to top.
    pub const ALL: [LayerId; 4] = [LayerId::Underlay, LayerId::Knot, LayerId::Construction, LayerId::Guides];

    /// The key in the `editor` block.
    pub fn key(self) -> &'static str {
        match self {
            LayerId::Underlay => "underlay",
            LayerId::Knot => "knot",
            LayerId::Construction => "construction",
            LayerId::Guides => "guides",
        }
    }

    /// The message id of its name.
    pub fn label_id(self) -> &'static str {
        match self {
            LayerId::Underlay => "layer-underlay",
            LayerId::Knot => "layer-knot",
            LayerId::Construction => "layer-construction",
            LayerId::Guides => "layer-guides",
        }
    }

    /// Whether the layer can be locked.
    pub fn lockable(self) -> bool {
        self != LayerId::Construction
    }
}

/// Visible and locked flags of one layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerState {
    /// Drawn.
    pub visible: bool,
    /// Not editable.
    pub locked: bool,
}

impl Default for LayerState {
    fn default() -> Self {
        LayerState { visible: true, locked: false }
    }
}

/// All four layers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Layers {
    states: [LayerState; 4],
}

impl Layers {
    fn idx(id: LayerId) -> usize {
        LayerId::ALL.iter().position(|l| *l == id).unwrap_or(0)
    }

    /// The state of a layer.
    pub fn get(&self, id: LayerId) -> LayerState {
        self.states[Self::idx(id)]
    }

    /// True when drawn.
    pub fn visible(&self, id: LayerId) -> bool {
        self.get(id).visible
    }

    /// True when locked.
    pub fn locked(&self, id: LayerId) -> bool {
        self.get(id).locked
    }

    /// Shows or hides a layer.
    pub fn set_visible(&mut self, id: LayerId, on: bool) {
        self.states[Self::idx(id)].visible = on;
    }

    /// Locks or unlocks a layer (no effect on Construction).
    pub fn set_locked(&mut self, id: LayerId, on: bool) {
        if id.lockable() {
            self.states[Self::idx(id)].locked = on;
        }
    }

    /// True when every layer is visible and unlocked.
    pub fn is_default(&self) -> bool {
        *self == Layers::default()
    }

    /// Reads the layers from the `editor` block (defaults for anything missing).
    pub fn read(doc: &Document) -> Layers {
        let mut l = Layers::default();
        let Some(Value::Object(m)) = doc.editor.ext.get(EDITOR_KEY) else { return l };
        for id in LayerId::ALL {
            if let Some(Value::Object(s)) = m.get(id.key()) {
                if let Some(v) = s.get("visible").and_then(Value::as_bool) {
                    l.set_visible(id, v);
                }
                if let Some(v) = s.get("locked").and_then(Value::as_bool) {
                    l.set_locked(id, v);
                }
            }
        }
        l
    }

    /// Writes the layers into the `editor` block (the key is removed when
    /// everything is at its default).
    pub fn write(&self, doc: &mut Document) {
        if self.is_default() {
            doc.editor.ext.remove(EDITOR_KEY);
            return;
        }
        let mut m = Map::new();
        for id in LayerId::ALL {
            let s = self.get(id);
            if s != LayerState::default() {
                let mut o = Map::new();
                o.insert("visible".into(), Value::Bool(s.visible));
                if id.lockable() {
                    o.insert("locked".into(), Value::Bool(s.locked));
                }
                m.insert(id.key().into(), Value::Object(o));
            }
        }
        doc.editor.ext.insert(EDITOR_KEY.into(), Value::Object(m));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Design, GridSource};

    #[test]
    fn layers_persist_in_the_editor_block() {
        let mut d = Document::new(Design::grid(GridSource::new(2, 2)), knotwork_geom::Style::default());
        let mut l = Layers::read(&d);
        assert!(l.is_default());
        l.set_visible(LayerId::Construction, false);
        l.set_locked(LayerId::Knot, true);
        l.set_locked(LayerId::Construction, true); // not lockable: ignored
        assert!(!l.locked(LayerId::Construction));
        l.write(&mut d);
        let bytes = knotwork_format::write(&d, knotwork_format::Layout::Pretty).unwrap();
        let back = knotwork_format::parse(&bytes).unwrap().document;
        let r = Layers::read(&back);
        assert_eq!(r, l);
        assert!(!r.visible(LayerId::Construction) && r.locked(LayerId::Knot) && r.visible(LayerId::Underlay));
        Layers::default().write(&mut d);
        assert!(d.editor.ext.get(EDITOR_KEY).is_none());
        assert_eq!(LayerId::ALL.map(|l| l.label_id()).len(), 4);
    }
}
