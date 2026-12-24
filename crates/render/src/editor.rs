//! Complete editor geometry with compact Crossing-pass metadata.

use alloc::{format, sync::Arc, vec::Vec};
use knotwork_geom::{Layer, Role, kurbo::Rect};

use crate::build::PreparedCrossing;
use crate::{DisplayItem, DisplayList, HitRegion, HitShape, HitTarget, ResolvedPaint};

/// A complete list. Crossing geometry and path strings are prepared before this
/// value exists; item access only projects current metadata onto shared paths.
#[derive(Clone, Debug)]
pub struct EditorDisplayList {
    pub(crate) base: DisplayList,
    pub(crate) crossings: Vec<Arc<[CrossingBinding]>>,
    pub(crate) passes: Vec<CrossingPass>,
}

#[derive(Clone, Debug)]
pub(crate) struct CrossingBinding {
    pub geometry: Arc<PreparedCrossing>,
    pub crossing: u32,
    pub over: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct CrossingPass {
    pub start: usize,
    pub group: usize,
    pub kind: usize,
    pub paints: Vec<ResolvedPaint>,
    pub indices: Arc<[u32]>,
}

impl From<DisplayList> for EditorDisplayList {
    fn from(base: DisplayList) -> Self {
        Self { base, crossings: Vec::new(), passes: Vec::new() }
    }
}

impl EditorDisplayList {
    /// Header and eagerly stored base items. `items` contains only the base;
    /// use `len`/`item` for the complete logical list.
    pub fn header(&self) -> &DisplayList {
        &self.base
    }

    /// Whether Crossing passes use the compact representation.
    pub fn is_compact(&self) -> bool {
        !self.passes.is_empty()
    }

    /// Number of complete logical items.
    pub fn len(&self) -> usize {
        self.passes.last().map_or(self.base.items.len(), |p| p.start + p.indices.len())
    }

    /// Whether there are no logical items.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Visits exact logical bounds in order without constructing item metadata.
    pub fn visit_bounds(&self, mut visit: impl FnMut(usize, Rect)) {
        for (i, item) in self.base.items.iter().enumerate() {
            visit(i, item.bbox);
        }
        for pass in &self.passes {
            for (i, &slot) in pass.indices.iter().enumerate() {
                let binding = self.binding(slot as usize);
                let paint = &pass.paints[binding.over];
                let pad = if paint.stroke.is_some() { paint.stroke_width * 0.5 } else { 0.0 };
                visit(pass.start + i, binding.geometry.path(pass.kind).raw.inflate(pad, pad));
            }
        }
    }

    /// Visits consecutive role/group runs without expanding Crossing passes.
    pub fn visit_runs(&self, mut visit: impl FnMut(usize, usize, Role, Option<&str>, Layer)) {
        let mut start = 0;
        while start < self.base.items.len() {
            let item = &self.base.items[start];
            let mut end = start + 1;
            while end < self.base.items.len()
                && self.base.items[end].group == item.group
                && self.base.items[end].layer == item.layer
                && self.base.items[end].role == item.role
            {
                end += 1;
            }
            visit(start, end, item.role, item.group.as_deref(), item.layer);
            start = end;
        }
        for pass in &self.passes {
            if pass.indices.is_empty() {
                continue;
            }
            let group = &self.base.groups[pass.group];
            visit(pass.start, pass.start + pass.indices.len(), Role::OverSegment, Some(&group.id), group.layer);
        }
    }

    fn binding(&self, i: usize) -> &CrossingBinding {
        &self.crossings[i / 256][i % 256]
    }

    fn locate(&self, i: usize) -> Option<(&CrossingPass, &CrossingBinding)> {
        let p = self.passes.get(self.passes.partition_point(|p| p.start <= i).checked_sub(1)?)?;
        Some((p, self.binding(*p.indices.get(i - p.start)? as usize)))
    }

    /// Exact bounds, without materializing metadata or visiting path elements.
    pub fn bbox(&self, i: usize) -> Rect {
        if let Some(it) = self.base.items.get(i) {
            return it.bbox;
        }
        let (p, b) = self.locate(i).expect("logical item ordinal");
        let path = b.geometry.path(p.kind);
        let paint = &p.paints[b.over];
        let pad = if paint.stroke.is_some() { paint.stroke_width * 0.5 } else { 0.0 };
        path.raw.inflate(pad, pad)
    }

    /// Role and group without allocating an item.
    pub fn role_group(&self, i: usize) -> (Role, Option<&str>, Layer) {
        if let Some(it) = self.base.items.get(i) {
            return (it.role, it.group.as_deref(), it.layer);
        }
        let (p, _) = self.locate(i).expect("logical item ordinal");
        let g = &self.base.groups[p.group];
        (Role::OverSegment, Some(&g.id), g.layer)
    }

    /// Projects one item. Shared geometry is never copied, computed or formatted.
    pub fn item(&self, i: usize) -> DisplayItem {
        if let Some(it) = self.base.items.get(i) {
            return it.clone();
        }
        let (p, b) = self.locate(i).expect("logical item ordinal");
        let path = b.geometry.path(p.kind);
        let paint = p.paints[b.over].clone();
        let body = p.kind == 2;
        DisplayItem {
            id: body.then(|| format!("crossing-{}", b.crossing)),
            role: Role::OverSegment,
            layer: self.base.groups[p.group].layer,
            z: i as u32,
            group: Some(self.base.groups[p.group].id.clone()),
            path: path.data.clone(),
            bbox: self.bbox(i),
            hit: body.then(|| HitRegion {
                target: HitTarget::Crossing(b.crossing),
                shape: HitShape::Stroke {
                    half_width: paint.stroke_width * 0.5,
                    path: path.hit_path.as_ref().unwrap().clone(),
                },
            }),
            paint,
        }
    }

    /// Explicit eager oracle/interop projection; performs metadata work only.
    pub fn to_display_list(&self) -> DisplayList {
        let mut list = self.base.clone();
        list.items.extend((list.items.len()..self.len()).map(|i| self.item(i)));
        list
    }

    /// Transfers ownership to bounded retirement; the published list cannot be
    /// read after its geometry starts retiring.
    pub fn into_disposal(self) -> EditorListDisposal {
        EditorListDisposal(self)
    }
}

/// Bounded destruction of a complete editor list's shared geometry.
pub struct EditorListDisposal(EditorDisplayList);

impl EditorListDisposal {
    /// Retires at most 256 shared records. True when no geometry blocks remain.
    pub fn step(&mut self) -> bool {
        self.0.crossings.pop();
        self.0.crossings.is_empty()
    }

    /// Returns base metadata for ordinary eager-list disposal. Call after `step`
    /// returns true to avoid disposing remaining geometry synchronously.
    pub fn into_header(self) -> DisplayList {
        self.0.base
    }
}
