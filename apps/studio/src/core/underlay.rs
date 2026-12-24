//! Reference-image underlay: an image placed in mm
//! beneath the knot to trace or compare against, with move/scale/rotate
//! handles, opacity, lock, hide and remove. Pure: placement maths, handle
//! hit-testing, natural-size sniffing (PNG, JPEG, SVG) and persistence.
//!
//! **Storage decision** (local-first): the underlay lives in the
//! Document's `editor` block (`editor.underlay`), never anywhere else and
//! never sent anywhere. Its placement is always stored; the image bytes are
//! stored (base64) only up to [`EMBED_LIMIT`] (1 MiB) so a traced sketch
//! travels with the `.knot` file without bloating it. A larger image stays
//! for the session only: the file keeps its name and placement, and the
//! editor warns that it must be imported again after reopening (a re-import
//! with the same name keeps the placement). Exports never contain it: the
//! embedded Document has the `underlay` key stripped ([`strip`]), and no
//! Scene, SVG, PNG, PDF or fabrication output draws it. Underlay changes are
//! editor settings like guides: not undo entries.

use std::rc::Rc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use knotwork_format::Document;
use serde_json::{Map, Value, json};

use super::geometry::{P2, RectMm};
use super::grid_tool::PointerKind;

/// The key in the Document's `editor` block.
pub const EDITOR_KEY: &str = "underlay";
/// Images up to this many bytes are stored in the Document.
pub const EMBED_LIMIT: usize = 1024 * 1024;
/// Smallest and largest scale (mm per image px).
const SCALE_RANGE: (f64, f64) = (1e-4, 100.0);
/// The rotate handle stands this far (px) above the image's top edge.
pub const ROTATE_HANDLE_PX: f64 = 28.0;

/// The placed image.
#[derive(Clone, Debug, PartialEq)]
pub struct Underlay {
    /// File name (re-import matches on it).
    pub name: String,
    /// `image/png`, `image/jpeg` or `image/svg+xml`.
    pub mime: String,
    /// The image as a `data:` URL; `None` when only the reference was kept
    /// (too large to store; import it again).
    pub data: Option<Rc<str>>,
    /// Size of the image file in bytes.
    pub bytes: usize,
    /// Natural size in image px.
    pub px: (f64, f64),
    /// Centre in Scene mm.
    pub centre: P2,
    /// Scale: mm per image px.
    pub mm_per_px: f64,
    /// Clockwise rotation, degrees.
    pub rotation_deg: f64,
    /// 0–1.
    pub opacity: f64,
    /// Handles off.
    pub locked: bool,
    /// Not drawn.
    pub hidden: bool,
}

/// Why an image cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnderlayError {
    /// Not a PNG, JPEG or SVG.
    Unsupported,
    /// Empty file.
    Empty,
}

/// One of the handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    /// Inside the image: move.
    Move,
    /// A corner: scale about the centre.
    Scale(u8),
    /// Above the top edge: rotate about the centre.
    Rotate,
}

/// A handle drag in progress.
#[derive(Clone, Debug, PartialEq)]
pub struct UnderlayDrag {
    /// Which handle.
    pub handle: Handle,
    /// Where it started (Scene mm).
    pub from: P2,
    /// The underlay when it started.
    pub start: Underlay,
}

/// The natural size of an image, sniffed from its header (`None` when unknown;
/// PNG and JPEG through `imagesize`, which also checks the signature).
pub fn natural_size(mime: &str, bytes: &[u8]) -> Option<(f64, f64)> {
    match mime {
        "image/png" | "image/jpeg" => {
            let s = imagesize::blob_size(bytes).ok()?;
            (s.width > 0 && s.height > 0).then_some((s.width as f64, s.height as f64))
        }
        "image/svg+xml" => svg_size(std::str::from_utf8(bytes).ok()?),
        _ => None,
    }
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let mut from = 0;
    while let Some(i) = tag[from..].find(name) {
        let at = from + i;
        from = at + name.len();
        let before = tag[..at].chars().next_back();
        if before.is_some_and(|c| !c.is_whitespace()) {
            continue;
        }
        let rest = tag[from..].trim_start().strip_prefix('=')?.trim_start();
        let q = rest.chars().next()?;
        if q != '"' && q != '\'' {
            return None;
        }
        let end = rest[1..].find(q)?;
        return Some(rest[1..1 + end].to_owned());
    }
    None
}

fn length(v: &str) -> Option<f64> {
    let v = v.trim();
    let (num, unit) = v.split_at(v.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(v.len()));
    let n: f64 = num.parse().ok()?;
    let k = match unit.trim() {
        "" | "px" => 1.0,
        "mm" => 96.0 / 25.4,
        "cm" => 960.0 / 25.4,
        "in" => 96.0,
        "pt" => 96.0 / 72.0,
        _ => return None,
    };
    (n > 0.0 && n.is_finite()).then_some(n * k)
}

fn svg_size(s: &str) -> Option<(f64, f64)> {
    let start = s.find("<svg")?;
    let tag = &s[start..start + s[start..].find('>')?];
    if let (Some(w), Some(h)) =
        (attr(tag, "width").and_then(|v| length(&v)), attr(tag, "height").and_then(|v| length(&v)))
    {
        return Some((w, h));
    }
    let vb: Vec<f64> = attr(tag, "viewBox")?
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|x| !x.is_empty())
        .filter_map(|x| x.parse().ok())
        .collect();
    (vb.len() == 4 && vb[2] > 0.0 && vb[3] > 0.0).then(|| (vb[2], vb[3]))
}

/// The image of a `data:` URL's base64 payload length, in bytes.
fn decoded_len(b64: &str) -> usize {
    let pad = b64.bytes().rev().take_while(|b| *b == b'=').count();
    (b64.len() / 4 * 3).saturating_sub(pad)
}

fn mime_ok(m: &str) -> bool {
    matches!(m, "image/png" | "image/jpeg" | "image/svg+xml")
}

impl Underlay {
    /// A new underlay from an image file, fitted inside `fit` (Scene mm; the
    /// drawing's bounds) and centred on it.
    pub fn from_bytes(name: &str, mime: &str, bytes: &[u8], fit: RectMm) -> Result<Underlay, UnderlayError> {
        if bytes.is_empty() {
            return Err(UnderlayError::Empty);
        }
        if !mime_ok(mime) {
            return Err(UnderlayError::Unsupported);
        }
        let px = natural_size(mime, bytes).unwrap_or((1000.0, 1000.0));
        let mut u = Underlay {
            name: name.to_owned(),
            mime: mime.to_owned(),
            data: Some(Rc::from(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))),
            bytes: bytes.len(),
            px,
            centre: P2::default(),
            mm_per_px: 0.1,
            rotation_deg: 0.0,
            opacity: 0.5,
            locked: false,
            hidden: false,
        };
        u.fit(fit);
        Ok(u)
    }

    /// Scales and centres the image to fit inside `r` (Scene mm), unrotated.
    pub fn fit(&mut self, r: RectMm) {
        let (w, h) = (r.width().max(1.0), r.height().max(1.0));
        self.mm_per_px = (w / self.px.0).min(h / self.px.1).clamp(SCALE_RANGE.0, SCALE_RANGE.1);
        self.centre = P2::new((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0);
        self.rotation_deg = 0.0;
    }

    /// True when the image bytes are stored in the Document.
    pub fn stored_inline(&self) -> bool {
        self.data.is_some() && self.bytes <= EMBED_LIMIT
    }

    /// Placed size, mm.
    pub fn size_mm(&self) -> (f64, f64) {
        (self.px.0 * self.mm_per_px, self.px.1 * self.mm_per_px)
    }

    fn to_world(&self, local: P2) -> P2 {
        let (s, c) = self.rotation_deg.to_radians().sin_cos();
        P2::new(self.centre.x + local.x * c - local.y * s, self.centre.y + local.x * s + local.y * c)
    }

    fn to_local(&self, p: P2) -> P2 {
        let (s, c) = self.rotation_deg.to_radians().sin_cos();
        let (dx, dy) = (p.x - self.centre.x, p.y - self.centre.y);
        P2::new(dx * c + dy * s, -dx * s + dy * c)
    }

    /// The four corners (Scene mm): top-left, top-right, bottom-right, bottom-left.
    pub fn corners(&self) -> [P2; 4] {
        let (w, h) = self.size_mm();
        let (hw, hh) = (w / 2.0, h / 2.0);
        [P2::new(-hw, -hh), P2::new(hw, -hh), P2::new(hw, hh), P2::new(-hw, hh)].map(|p| self.to_world(p))
    }

    /// The rotate handle (Scene mm) at `px_per_mm`.
    pub fn rotate_handle(&self, px_per_mm: f64) -> P2 {
        let (_, h) = self.size_mm();
        self.to_world(P2::new(0.0, -h / 2.0 - ROTATE_HANDLE_PX / px_per_mm.max(1e-9)))
    }

    /// The handle under a Scene-mm point (locked or hidden underlays have none).
    pub fn hit(&self, at: P2, px_per_mm: f64, pointer: PointerKind) -> Option<Handle> {
        if self.locked || self.hidden {
            return None;
        }
        let r = pointer.hit_radius_px(0.0).min(24.0) / px_per_mm.max(1e-9);
        if self.rotate_handle(px_per_mm).dist(at) <= r {
            return Some(Handle::Rotate);
        }
        let corners = self.corners();
        if let Some(i) = (0..4)
            .filter(|i| corners[*i].dist(at) <= r)
            .min_by(|a, b| corners[*a].dist(at).total_cmp(&corners[*b].dist(at)))
        {
            return Some(Handle::Scale(i as u8));
        }
        let l = self.to_local(at);
        let (w, h) = self.size_mm();
        (l.x.abs() <= w / 2.0 && l.y.abs() <= h / 2.0).then_some(Handle::Move)
    }

    /// The SVG `transform` of an `<image>` drawn at `x = −w/2, y = −h/2` with
    /// the list offset applied.
    pub fn transform(&self, offset: P2) -> String {
        let n = |v: f64| knotwork_geom::format_number(v, 4);
        format!(
            "translate({} {}) rotate({})",
            n(self.centre.x + offset.x),
            n(self.centre.y + offset.y),
            n(self.rotation_deg)
        )
    }
}

impl UnderlayDrag {
    /// The underlay after dragging the handle from `from` to `to` (Scene
    /// mm); `snap` rounds rotations to 15° (Shift).
    pub fn apply(&self, to: P2, snap: bool) -> Underlay {
        let s = &self.start;
        let mut u = s.clone();
        let c = s.centre;
        match self.handle {
            Handle::Move => u.centre = P2::new(c.x + to.x - self.from.x, c.y + to.y - self.from.y),
            Handle::Scale(_) => {
                let d0 = self.from.dist(c);
                let d1 = to.dist(c);
                if d0 > 1e-9 && d1 > 1e-9 {
                    u.mm_per_px = (s.mm_per_px * d1 / d0).clamp(SCALE_RANGE.0, SCALE_RANGE.1);
                }
            }
            Handle::Rotate => {
                let a0 = (self.from.y - c.y).atan2(self.from.x - c.x);
                let a1 = (to.y - c.y).atan2(to.x - c.x);
                let mut deg = s.rotation_deg + (a1 - a0).to_degrees();
                if snap {
                    deg = (deg / 15.0).round() * 15.0;
                }
                u.rotation_deg = deg.rem_euclid(360.0);
            }
        }
        u
    }
}

/// How an underlay was stored by [`write()`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stored {
    /// Image and placement in the Document.
    Inline,
    /// Placement only: the image is too large (or was never available).
    ReferenceOnly,
}

/// Writes the underlay (or removes it with `None`) into the `editor` block.
pub fn write(doc: &mut Document, u: Option<&Underlay>) -> Option<Stored> {
    let Some(u) = u else {
        doc.editor.ext.remove(EDITOR_KEY);
        return None;
    };
    let r = |v: f64, k: f64| (v * k).round() / k;
    let mut m = json!({
        "name": u.name,
        "mime": u.mime,
        "bytes": u.bytes,
        "px": [u.px.0, u.px.1],
        "centre": [r(u.centre.x, 1e3), r(u.centre.y, 1e3)],
        "mm_per_px": r(u.mm_per_px, 1e7),
        "rotation_deg": r(u.rotation_deg, 1e3),
        "opacity": r(u.opacity, 1e3),
        "locked": u.locked,
        "hidden": u.hidden,
    });
    let stored = if u.stored_inline() {
        let d = u.data.as_deref().unwrap_or_default();
        let b64 = d.split_once(";base64,").map_or("", |(_, b)| b);
        m["data"] = Value::String(b64.to_owned());
        Stored::Inline
    } else {
        Stored::ReferenceOnly
    };
    doc.editor.ext.insert(EDITOR_KEY.into(), m);
    Some(stored)
}

/// Reads the underlay from the `editor` block (`data: None` when only the
/// reference was stored).
pub fn read(doc: &Document) -> Option<Underlay> {
    let m: &Map<String, Value> = doc.editor.ext.get(EDITOR_KEY)?.as_object()?;
    let f = |k: &str| m.get(k).and_then(Value::as_f64).filter(|v| v.is_finite());
    let pair = |k: &str| {
        let a = m.get(k)?.as_array()?;
        Some((a.first()?.as_f64()?, a.get(1)?.as_f64()?))
    };
    let mime = m.get("mime")?.as_str()?.to_owned();
    if !mime_ok(&mime) {
        return None;
    }
    let data = m
        .get("data")
        .and_then(Value::as_str)
        .filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b)))
        .map(|d| Rc::from(format!("data:{mime};base64,{d}")));
    let px = pair("px").filter(|(w, h)| *w > 0.0 && *h > 0.0)?;
    let centre = pair("centre").map_or(P2::default(), |(x, y)| P2::new(x, y));
    let bytes = m
        .get("bytes")
        .and_then(Value::as_u64)
        .map_or_else(|| m.get("data").and_then(Value::as_str).map_or(0, decoded_len), |b| b as usize);
    Some(Underlay {
        name: m.get("name").and_then(Value::as_str).unwrap_or("").to_owned(),
        mime,
        data,
        bytes,
        px,
        centre,
        mm_per_px: f("mm_per_px").unwrap_or(0.1).clamp(SCALE_RANGE.0, SCALE_RANGE.1),
        rotation_deg: f("rotation_deg").unwrap_or(0.0),
        opacity: f("opacity").unwrap_or(0.5).clamp(0.0, 1.0),
        locked: m.get("locked").and_then(Value::as_bool).unwrap_or(false),
        hidden: m.get("hidden").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// Removes the underlay from a Document about to be embedded in an export
/// ("never exported").
pub fn strip(doc: &mut Document) {
    doc.editor.ext.remove(EDITOR_KEY);
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Design, GridSource};

    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        b.extend(w.to_be_bytes());
        b.extend(h.to_be_bytes());
        b.extend([8, 6, 0, 0, 0]);
        b
    }

    fn jpeg(w: u16, h: u16) -> Vec<u8> {
        let mut b = vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 0, 0, 0xFF, 0xC0, 0, 11, 8];
        b.extend(h.to_be_bytes());
        b.extend(w.to_be_bytes());
        b.extend([3, 0, 0, 0, 0, 0, 0]);
        b
    }

    fn doc() -> Document {
        Document::new(Design::grid(GridSource::new(4, 4)), knotwork_geom::Style::default())
    }

    #[test]
    fn natural_sizes() {
        assert_eq!(natural_size("image/png", &png(640, 480)), Some((640.0, 480.0)));
        assert_eq!(natural_size("image/jpeg", &jpeg(300, 200)), Some((300.0, 200.0)));
        let svg =
            br#"<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg" width="210mm" height="100mm"></svg>"#;
        let (w, h) = natural_size("image/svg+xml", svg).unwrap();
        assert!((w - 210.0 * 96.0 / 25.4).abs() < 1e-6 && (h - 100.0 * 96.0 / 25.4).abs() < 1e-6);
        let svg = br#"<svg viewBox="0 0 120 60"><rect/></svg>"#;
        assert_eq!(natural_size("image/svg+xml", svg), Some((120.0, 60.0)));
        assert_eq!(natural_size("image/png", b"short"), None);
    }

    #[test]
    fn decoded_len_discounts_padding() {
        assert_eq!(decoded_len("Zm9vYmE="), 5);
        assert_eq!(decoded_len("Zg=="), 1);
        assert_eq!(decoded_len(""), 0);
    }

    #[test]
    fn placement_fits_and_handles_move_scale_rotate() {
        let fit = RectMm { x0: 0.0, y0: 0.0, x1: 100.0, y1: 50.0 };
        let u = Underlay::from_bytes("a.png", "image/png", &png(400, 400), fit).unwrap();
        assert_eq!(u.size_mm(), (50.0, 50.0), "fits the shorter side");
        assert_eq!(u.centre, P2::new(50.0, 25.0));
        let k = 4.0; // px per mm
        assert_eq!(u.hit(P2::new(50.0, 25.0), k, PointerKind::Mouse), Some(Handle::Move));
        assert_eq!(u.hit(P2::new(75.0, 50.0), k, PointerKind::Mouse), Some(Handle::Scale(2)));
        assert_eq!(u.hit(u.rotate_handle(k), k, PointerKind::Touch), Some(Handle::Rotate));
        assert_eq!(u.hit(P2::new(200.0, 200.0), k, PointerKind::Mouse), None);
        // Move.
        let d = UnderlayDrag { handle: Handle::Move, from: P2::new(50.0, 25.0), start: u.clone() };
        assert_eq!(d.apply(P2::new(60.0, 20.0), false).centre, P2::new(60.0, 20.0));
        // Scale about the centre: a corner dragged twice as far doubles the size.
        let d = UnderlayDrag { handle: Handle::Scale(2), from: P2::new(75.0, 50.0), start: u.clone() };
        let s = d.apply(P2::new(100.0, 75.0), false);
        assert!((s.size_mm().0 - 100.0).abs() < 1e-9);
        assert_eq!(s.centre, u.centre);
        // Rotate a quarter turn clockwise (screen y down), snapped to 15°.
        let top = u.rotate_handle(k);
        let d = UnderlayDrag { handle: Handle::Rotate, from: top, start: u.clone() };
        let r = d.apply(P2::new(u.centre.x + 40.0, u.centre.y + 1.0), true);
        assert_eq!(r.rotation_deg, 90.0);
        // Rotated corners stay the same distance from the centre.
        for c in r.corners() {
            assert!((c.dist(r.centre) - (2.0f64.sqrt() * 25.0)).abs() < 1e-9);
        }
        // Locked: no handles.
        let mut l = u.clone();
        l.locked = true;
        assert_eq!(l.hit(P2::new(50.0, 25.0), k, PointerKind::Mouse), None);
    }

    #[test]
    fn small_images_are_stored_large_ones_keep_only_the_reference() {
        let fit = RectMm { x0: 0.0, y0: 0.0, x1: 40.0, y1: 40.0 };
        let mut d = doc();
        let u = Underlay::from_bytes("small.png", "image/png", &png(10, 10), fit).unwrap();
        assert_eq!(write(&mut d, Some(&u)), Some(Stored::Inline));
        // Survives a save and reopen.
        let bytes = knotwork_format::write(&d, knotwork_format::Layout::Pretty).unwrap();
        let back = knotwork_format::parse(&bytes).unwrap().document;
        assert_eq!(read(&back), Some(u.clone()));
        // A large image: placement only.
        let mut big = png(4000, 3000);
        big.resize(EMBED_LIMIT + 10, 0);
        let mut b = Underlay::from_bytes("big.png", "image/png", &big, fit).unwrap();
        b.opacity = 0.3;
        assert!(!b.stored_inline());
        assert_eq!(write(&mut d, Some(&b)), Some(Stored::ReferenceOnly));
        let r = read(&d).unwrap();
        assert_eq!(r.data, None);
        assert_eq!((r.name.as_str(), r.opacity, r.px, r.bytes), ("big.png", 0.3, (4000.0, 3000.0), EMBED_LIMIT + 10));
        // Exports strip it; removal clears it.
        let mut e = d.clone();
        strip(&mut e);
        assert!(read(&e).is_none());
        write(&mut d, None);
        assert!(d.editor.ext.get(EDITOR_KEY).is_none());
        assert_eq!(Underlay::from_bytes("x.gif", "image/gif", b"GIF89a", fit), Err(UnderlayError::Unsupported));
    }
}
