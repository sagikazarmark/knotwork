//! Fixtures and PDF inspection helpers.
#![allow(dead_code)]

use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_geom::{GeometryMode, LayoutOptions, Purpose, Scene, Style, layout};
use lopdf::content::Content;
use lopdf::{Document, Object};

pub fn plait(cols: u32, rows: u32) -> Design {
    Design::grid(GridSource::new(cols, rows))
}

pub fn breaks_5x7() -> Design {
    let mut d = plait(5, 7);
    for (x, y, b) in [
        (2, 1, Break::Vertical),
        (4, 3, Break::Horizontal),
        (5, 4, Break::Vertical),
        (7, 6, Break::Horizontal),
        (3, 8, Break::Vertical),
        (6, 11, Break::Horizontal),
        (8, 9, Break::Vertical),
    ] {
        d.set_break(Pivot::new(x, y), b).unwrap();
    }
    d
}

pub fn scene(d: &Design, purpose: Purpose, mode: Option<GeometryMode>) -> Scene {
    let knot = d.weave().unwrap();
    layout(&knot, d, &Style::default(), purpose, &LayoutOptions { mode, ..Default::default() }).unwrap()
}

pub fn print_scene(d: &Design) -> Scene {
    scene(d, Purpose::Print, None)
}

pub fn transfer_scene(d: &Design) -> Scene {
    scene(d, Purpose::TransferSheet, Some(GeometryMode::True))
}

pub struct Pdf {
    pub doc: Document,
}

pub fn num(o: &Object) -> f64 {
    match o {
        Object::Integer(i) => *i as f64,
        Object::Real(r) => *r,
        other => panic!("not a number: {other:?}"),
    }
}

impl Pdf {
    pub fn load(bytes: &[u8]) -> Pdf {
        Pdf { doc: Document::load_mem(bytes).expect("valid PDF") }
    }

    pub fn page_ids(&self) -> Vec<lopdf::ObjectId> {
        self.doc.get_pages().into_values().collect()
    }

    pub fn media_box(&self, page: usize) -> Vec<f64> {
        let id = self.page_ids()[page];
        let dict = self.doc.get_object(id).unwrap().as_dict().unwrap();
        dict.get(b"MediaBox").unwrap().as_array().unwrap().iter().map(num).collect()
    }

    /// Decompressed, decoded content stream of a page.
    pub fn ops(&self, page: usize) -> Vec<lopdf::content::Operation> {
        let id = self.page_ids()[page];
        let raw = self.doc.get_page_content(id);
        Content::decode(&raw).expect("decodable content").operations
    }

    pub fn info(&self, key: &[u8]) -> Option<String> {
        let info = self.doc.trailer.get(b"Info").ok()?;
        let id = info.as_reference().ok()?;
        let dict = self.doc.get_object(id).ok()?.as_dict().ok()?;
        let s = dict.get(key).ok()?.as_str().ok()?;
        Some(String::from_utf8_lossy(s).into_owned())
    }
}

/// A 2×3 affine `[a b c d e f]` in PDF convention (`p' = p × M`).
#[derive(Clone, Copy, Debug)]
pub struct M([f64; 6]);

impl M {
    pub const ID: M = M([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    /// `self × other` (apply self first, then other).
    pub fn then(self, o: M) -> M {
        let [a, b, c, d, e, f] = self.0;
        let [a2, b2, c2, d2, e2, f2] = o.0;
        M([
            a * a2 + b * c2,
            a * b2 + b * d2,
            c * a2 + d * c2,
            c * b2 + d * d2,
            e * a2 + f * c2 + e2,
            e * b2 + f * d2 + f2,
        ])
    }

    pub fn apply(self, x: f64, y: f64) -> (f64, f64) {
        let [a, b, c, d, e, f] = self.0;
        (a * x + c * y + e, b * x + d * y + f)
    }
}

/// Straight line segments (`m … l`) of every stroked path on a page, in
/// device space (pt), with the CTM tracked through `q`/`Q`/`cm`.
pub fn device_lines(ops: &[lopdf::content::Operation]) -> Vec<((f64, f64), (f64, f64))> {
    let mut ctm = M::ID;
    let mut stack = Vec::new();
    let mut cur: Option<(f64, f64)> = None;
    let mut pending = Vec::new();
    let mut out = Vec::new();
    for op in ops {
        let n: Vec<f64> =
            op.operands.iter().filter(|o| matches!(o, Object::Integer(_) | Object::Real(_))).map(num).collect();
        match op.operator.as_str() {
            "q" => stack.push(ctm),
            "Q" => ctm = stack.pop().unwrap_or(M::ID),
            "cm" => ctm = M([n[0], n[1], n[2], n[3], n[4], n[5]]).then(ctm),
            "m" => cur = Some(ctm.apply(n[0], n[1])),
            "l" => {
                let p = ctm.apply(n[0], n[1]);
                if let Some(c) = cur {
                    pending.push((c, p));
                }
                cur = Some(p);
            }
            "c" => cur = Some(ctm.apply(n[4], n[5])),
            "v" | "y" => cur = Some(ctm.apply(n[2], n[3])),
            "S" | "s" | "B" | "B*" | "b" | "b*" => out.append(&mut pending),
            "n" | "f" | "F" | "f*" => pending.clear(),
            _ => {}
        }
    }
    out
}

/// Operators that fill.
pub const FILL_OPS: [&str; 7] = ["f", "F", "f*", "B", "B*", "b", "b*"];
