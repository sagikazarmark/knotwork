//! The canvas list seam. Geometry is complete; only item metadata is projected.

use knotwork_geom::{Layer, Role, kurbo::Rect};
use knotwork_render::{DisplayItem, DisplayList, EditorDisplayList};

/// Complete logical editor list, with an explicit eager interop operation.
#[derive(Clone, Debug)]
pub struct EditorList(EditorDisplayList);

impl From<DisplayList> for EditorList {
    fn from(list: DisplayList) -> Self {
        Self(list.into())
    }
}
impl From<EditorDisplayList> for EditorList {
    fn from(list: EditorDisplayList) -> Self {
        Self(list)
    }
}
impl EditorList {
    /// Complete root/group metadata. Items here are the eager base only.
    pub fn header(&self) -> &DisplayList {
        self.0.header()
    }
    /// Complete number of logical items.
    pub fn len(&self) -> usize {
        self.0.len()
    }
    /// Whether no items exist.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Exact current item; never prepares geometry or path strings.
    pub fn item(&self, i: usize) -> DisplayItem {
        self.0.item(i)
    }
    /// Exact item bounds without metadata allocation.
    pub fn bbox(&self, i: usize) -> Rect {
        self.0.bbox(i)
    }
    /// Visits all bounds without allocating logical item metadata.
    pub fn visit_bounds(&self, visit: impl FnMut(usize, Rect)) {
        self.0.visit_bounds(visit);
    }
    /// Role, enclosing group and layer without metadata allocation.
    pub fn role_group(&self, i: usize) -> (Role, Option<&str>, Layer) {
        self.0.role_group(i)
    }
    /// Full ordered metadata projection, for eager callers and oracles.
    pub fn to_display_list(&self) -> DisplayList {
        self.0.to_display_list()
    }
    /// Whether this uses compact Crossing passes.
    pub fn is_compact(&self) -> bool {
        self.0.is_compact()
    }
    /// Visits logical runs without enumerating Crossing metadata.
    pub fn visit_runs(&self, visit: impl FnMut(usize, usize, Role, Option<&str>, Layer)) {
        self.0.visit_runs(visit);
    }
    /// Transfer this complete value to bounded retirement.
    pub fn into_disposal(self) -> knotwork_render::EditorListDisposal {
        self.0.into_disposal()
    }
}
impl PartialEq for EditorList {
    fn eq(&self, other: &Self) -> bool {
        self.to_display_list() == other.to_display_list()
    }
}
