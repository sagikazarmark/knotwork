//! The SVG writer: a decision-free serialiser of a [`DisplayList`].

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use knotwork_geom::{Rgba, format_number};

use crate::types::{Attr, DisplayItem, DisplayList, FillRule, Flavour, Group, GroupKind, LineCap, LineJoin};
use crate::types::{MITER_LIMIT, ResolvedPaint, SvgOptions};

fn alpha(c: Rgba) -> String {
    format_number(f64::from(c.3) / 255.0, 3)
}

/// The SVG presentation attributes of a paint, exactly as [`write_svg`] writes
/// them on a `<path>` (before hoisting shared attributes onto groups): in a
/// fixed order (`fill`, `fill-opacity`, `fill-rule`, `stroke`,
/// `stroke-opacity`, `stroke-width`, `stroke-linecap`, `stroke-linejoin`,
/// `stroke-miterlimit`, `stroke-dasharray`, `opacity`), numbers at 3
/// decimals, colours as `#rrggbb`. Default values are omitted except
/// `fill="none"`; with `fabrication` (cutter output) opacity and dash
/// attributes are never emitted. Editors that render a [`DisplayList`] as DOM
/// elements use this to stay byte-identical with the SVG writer.
///
/// ```
/// use knotwork_render::{LineCap, ResolvedPaint, Rgba, paint_attrs};
///
/// let p = ResolvedPaint::stroke(Rgba(0, 0, 0, 128), 0.5, LineCap::Butt);
/// let a = paint_attrs(&p, false);
/// assert_eq!(a[0], ("fill", "none".to_string()));
/// assert!(a.contains(&("stroke-opacity", "0.502".to_string())));
/// assert!(!paint_attrs(&p, true).iter().any(|(k, _)| *k == "stroke-opacity"));
/// ```
pub fn paint_attrs(p: &ResolvedPaint, fabrication: bool) -> Vec<Attr> {
    let fab = fabrication;
    let mut v: Vec<Attr> = Vec::with_capacity(8);
    let url = p.pattern.as_ref().filter(|_| !fab).map(|id| format!("url(#{id})"));
    match p.fill {
        Some(c) => {
            v.push(("fill", url.clone().unwrap_or_else(|| c.hex_rgb())));
            if c.3 != 255 && !fab && url.is_none() {
                v.push(("fill-opacity", alpha(c)));
            }
            let rule = match p.fill_rule {
                FillRule::NonZero => "nonzero",
                FillRule::EvenOdd => "evenodd",
            };
            v.push(("fill-rule", String::from(rule)));
        }
        None => {
            v.push(("fill", String::from("none")));
            // Compound stencil paths keep their rule even unfilled (cutters read it).
            if p.fill_rule == FillRule::EvenOdd {
                v.push(("fill-rule", String::from("evenodd")));
            }
        }
    }
    if let Some(c) = p.stroke {
        let url = if p.fill.is_some() { None } else { url };
        v.push(("stroke", url.clone().unwrap_or_else(|| c.hex_rgb())));
        if c.3 != 255 && !fab && url.is_none() {
            v.push(("stroke-opacity", alpha(c)));
        }
        v.push(("stroke-width", format_number(p.stroke_width, 3)));
        let cap = match p.linecap {
            LineCap::Butt => "butt",
            LineCap::Round => "round",
        };
        v.push(("stroke-linecap", String::from(cap)));
        match p.linejoin {
            LineJoin::Round => v.push(("stroke-linejoin", String::from("round"))),
            LineJoin::Miter => {
                v.push(("stroke-linejoin", String::from("miter")));
                v.push(("stroke-miterlimit", format_number(MITER_LIMIT, 3)));
            }
        }
        if let (Some(d), false) = (&p.dash, fab) {
            let s: Vec<String> = d.iter().map(|x| format_number(*x, 3)).collect();
            v.push(("stroke-dasharray", s.join(" ")));
        }
    }
    if p.opacity < 1.0 && !fab {
        v.push(("opacity", format_number(f64::from(p.opacity.max(0.0)), 3)));
    }
    v
}

fn intersect(acc: &mut Option<Vec<Attr>>, other: &[Attr]) {
    match acc {
        None => *acc = Some(other.to_vec()),
        Some(a) => a.retain(|x| other.contains(x)),
    }
}

/// Attribute hoisting, fed one item at a time: each group carries every paint
/// attribute shared by all its descendants (minus what its parent already
/// carries).
pub(crate) struct Hoister {
    fab: bool,
    /// Per group: the attributes every item so far shares.
    full: Vec<Option<Vec<Attr>>>,
    /// Per group: the item last intersected (a repeat of its paint changes nothing).
    last: Vec<Option<usize>>,
    /// A small per-list palette. Per-Strand colours interleave in Crossing
    /// order; a single-entry memo reformats every attribute at every Crossing.
    memo: Vec<(ResolvedPaint, Vec<Attr>)>,
}

impl Hoister {
    /// Intersects a logical pass's paint without requiring an eager item.
    pub(crate) fn add_projected(&mut self, g: usize, paint: &ResolvedPaint) {
        if self.full.len() <= g {
            self.full.resize(g + 1, None);
            self.last.resize(g + 1, None);
        }
        let attrs = paint_attrs(paint, self.fab);
        intersect(&mut self.full[g], &attrs);
    }
    pub(crate) fn new(fab: bool) -> Hoister {
        Hoister { fab, full: Vec::new(), last: Vec::new(), memo: Vec::new() }
    }

    /// Adds the paint of the next item (index `items.len()`) of group `g`.
    pub(crate) fn add(&mut self, g: usize, paint: &ResolvedPaint, items: &[DisplayItem]) {
        if self.full.len() <= g {
            self.full.resize(g + 1, None);
            self.last.resize(g + 1, None);
        }
        if self.last[g].is_some_and(|i| items[i].paint == *paint) {
            return;
        }
        self.last[g] = Some(items.len());
        let slot = self.memo.iter().position(|(p, _)| p == paint).unwrap_or_else(|| {
            let entry = (paint.clone(), paint_attrs(paint, self.fab));
            if self.memo.len() < 32 {
                self.memo.push(entry);
                self.memo.len() - 1
            } else {
                self.memo[31] = entry;
                31
            }
        });
        intersect(&mut self.full[g], &self.memo[slot].1);
    }

    /// Sets every group's `attrs` and `inherited`.
    pub(crate) fn finish(mut self, groups: &mut [Group]) {
        let n = groups.len();
        self.full.resize(n, None);
        let mut full = self.full;
        // Children are created after their parents: fold bottom-up.
        for g in (0..n).rev() {
            if let (Some(p), Some(f)) = (groups[g].parent, full[g].clone()) {
                intersect(&mut full[p], &f);
            }
        }
        for g in 0..n {
            let mine = full[g].clone().unwrap_or_default();
            let parent: Vec<Attr> = groups[g].parent.and_then(|p| full[p].clone()).unwrap_or_default();
            groups[g].attrs = mine.iter().filter(|a| !parent.contains(a)).cloned().collect();
            groups[g].inherited = mine;
        }
    }
}

fn escape(out: &mut String, s: &str) {
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}

struct W {
    out: String,
    pretty: bool,
}

impl W {
    fn indent(&mut self, depth: usize) {
        if self.pretty {
            for _ in 0..depth {
                self.out.push(' ');
            }
        }
    }

    fn attr(&mut self, name: &str, value: &str) {
        self.out.push(' ');
        self.out.push_str(name);
        self.out.push_str("=\"");
        escape(&mut self.out, value);
        self.out.push('"');
    }

    fn text_el(&mut self, depth: usize, tag: &str, text: &str) {
        self.indent(depth);
        self.out.push('<');
        self.out.push_str(tag);
        self.out.push('>');
        escape(&mut self.out, text);
        self.out.push_str("</");
        self.out.push_str(tag);
        self.out.push_str(">\n");
    }
}

/// Serialises a DisplayList. Infallible and deterministic; the root
/// start tag is on its own line followed by a newline;
/// never emits `<metadata>` or comments. Pretty and compact output differ only
/// in indentation.
pub fn write_svg(list: &DisplayList, opts: &SvgOptions) -> String {
    let fab = list.fabrication || opts.fabrication;
    let inkscape = opts.flavour == Flavour::Inkscape;
    let est: usize = list.items.iter().map(|i| i.d.len() + 48).sum::<usize>() + list.groups.len() * 96 + 1024;
    let mut w = W { out: String::with_capacity(est), pretty: opts.pretty };
    if opts.xml_decl {
        w.out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    }
    let (sw, sh) = (format_number(list.size.width, 3), format_number(list.size.height, 3));
    w.out.push_str("<svg");
    w.attr("xmlns", "http://www.w3.org/2000/svg");
    if inkscape {
        w.attr("xmlns:inkscape", "http://www.inkscape.org/namespaces/inkscape");
    }
    w.attr("width", &format!("{sw}mm"));
    w.attr("height", &format!("{sh}mm"));
    w.attr("viewBox", &format!("0 0 {sw} {sh}"));
    w.attr("version", "1.1");
    if let (Some(lang), false) = (&opts.lang, fab) {
        w.attr("xml:lang", lang);
    }
    w.out.push_str(">\n");
    if opts.a11y {
        w.text_el(1, "title", &list.title);
        w.text_el(1, "desc", &list.desc);
    }
    if !fab && !list.defs.is_empty() {
        w.indent(1);
        w.out.push_str("<defs>\n");
        write_defs(&mut w, list, 2);
        w.indent(1);
        w.out.push_str("</defs>\n");
    }
    if let (true, false, Some(bg)) = (list.background_rect, fab, list.background) {
        w.indent(1);
        w.out.push_str("<rect");
        w.attr("id", "background");
        w.attr("width", &sw);
        w.attr("height", &sh);
        w.attr("fill", &bg.hex_rgb());
        if bg.3 != 255 {
            w.attr("fill-opacity", &alpha(bg));
        }
        w.out.push_str("/>\n");
    }

    let by_id: BTreeMap<&str, usize> = list.groups.iter().enumerate().map(|(i, g)| (g.id.as_str(), i)).collect();
    let chain_of = |gi: Option<usize>| -> Vec<usize> {
        let mut v = Vec::new();
        let mut cur = gi;
        while let Some(g) = cur {
            v.push(g);
            cur = list.groups[g].parent;
        }
        v.reverse();
        v
    };
    let mut open: Vec<usize> = Vec::new();
    // The attributes of the last paint written (consecutive items mostly share one).
    let mut memo: Option<(&ResolvedPaint, Vec<Attr>)> = None;
    for it in &list.items {
        let gi = it.group.as_deref().and_then(|id| by_id.get(id).copied());
        let chain = chain_of(gi);
        let keep = open.iter().zip(&chain).take_while(|(a, b)| a == b).count();
        while open.len() > keep {
            open.pop();
            w.indent(open.len() + 1);
            w.out.push_str("</g>\n");
        }
        for &g in &chain[keep..] {
            let grp = &list.groups[g];
            w.indent(open.len() + 1);
            w.out.push_str("<g");
            if grp.kind != GroupKind::Strand || opts.ids {
                w.attr("id", &grp.id);
            }
            if grp.kind == GroupKind::Layer && inkscape {
                w.attr("inkscape:groupmode", "layer");
                w.attr("inkscape:label", grp.label.as_deref().unwrap_or(""));
            }
            for (k, v) in &grp.attrs {
                w.attr(k, v);
            }
            w.out.push_str(">\n");
            open.push(g);
            if let (true, Some(t)) = (opts.a11y, &grp.title) {
                w.text_el(open.len() + 1, "title", t);
            }
        }
        w.indent(open.len() + 1);
        w.out.push_str("<path");
        if let (Some(id), true) = (&it.id, opts.ids) {
            w.attr("id", id);
        }
        let inherited: &[Attr] = gi.map(|g| list.groups[g].inherited.as_slice()).unwrap_or(&[]);
        if memo.as_ref().is_none_or(|(p, _)| *p != &it.paint) {
            memo = Some((&it.paint, paint_attrs(&it.paint, fab)));
        }
        for (k, v) in memo.iter().flat_map(|m| &m.1) {
            if !inherited.iter().any(|(ik, iv)| ik == k && iv == v) {
                w.attr(k, v);
            }
        }
        w.attr("d", &it.d);
        w.out.push_str("/>\n");
    }
    while open.pop().is_some() {
        w.indent(open.len() + 1);
        w.out.push_str("</g>\n");
    }
    w.out.push_str("</svg>\n");
    w.out
}

fn write_defs(w: &mut W, list: &DisplayList, depth: usize) {
    for d in &list.defs {
        let t = format_number(d.tile_mm, 3);
        w.indent(depth);
        w.out.push_str("<pattern");
        w.attr("id", &d.id);
        w.attr("patternUnits", "userSpaceOnUse");
        w.attr("x", "0");
        w.attr("y", "0");
        w.attr("width", &t);
        w.attr("height", &t);
        w.out.push_str(">\n");
        for (path, paint) in &d.shapes {
            w.indent(depth + 1);
            w.out.push_str("<path");
            for (k, v) in paint_attrs(paint, false) {
                w.attr(k, &v);
            }
            w.attr("d", path);
            w.out.push_str("/>\n");
        }
        w.indent(depth);
        w.out.push_str("</pattern>\n");
    }
}

/// The contents of the list's `<defs>` (its `<pattern>` elements) exactly as
/// [`write_svg`] writes them, compact; empty when the list has none. Editors
/// that draw a [`DisplayList`] as DOM elements put it in their own `<defs>`
/// so `url(#…)` paints resolve.
pub fn defs_svg(list: &DisplayList) -> String {
    let mut w = W { out: String::new(), pretty: false };
    if !list.fabrication {
        write_defs(&mut w, list, 0);
    }
    w.out
}
