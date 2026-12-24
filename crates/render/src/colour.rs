//! Colouring, palettes and contrast.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use knotwork_geom::{Colouring, Palette, Rgb, Rgba, Scene};

use crate::Warning;

const OKABE_ITO: [Rgb; 8] = [
    Rgb(0xe6, 0x9f, 0x00),
    Rgb(0x56, 0xb4, 0xe9),
    Rgb(0x00, 0x9e, 0x73),
    Rgb(0xf0, 0xe4, 0x42),
    Rgb(0x00, 0x72, 0xb2),
    Rgb(0xd5, 0x5e, 0x00),
    Rgb(0xcc, 0x79, 0xa7),
    Rgb(0x00, 0x00, 0x00),
];

const TOL_BRIGHT: [Rgb; 7] = [
    Rgb(0x44, 0x77, 0xaa),
    Rgb(0xee, 0x66, 0x77),
    Rgb(0x22, 0x88, 0x33),
    Rgb(0xcc, 0xbb, 0x44),
    Rgb(0x66, 0xcc, 0xee),
    Rgb(0xaa, 0x33, 0x77),
    Rgb(0xbb, 0xbb, 0xbb),
];

const HIGH_CONTRAST: [Rgb; 6] = [
    Rgb(0x00, 0x00, 0x00),
    Rgb(0xff, 0xff, 0xff),
    Rgb(0xff, 0xd7, 0x00),
    Rgb(0x00, 0x57, 0xe7),
    Rgb(0xd6, 0x2d, 0x20),
    Rgb(0x00, 0x87, 0x44),
];

/// 20, 37.5, 55, 72.5 and 90 %K (`v = round(255·(1 − k/100))`).
const GREYS: [Rgb; 5] = [Rgb(204, 204, 204), Rgb(159, 159, 159), Rgb(115, 115, 115), Rgb(70, 70, 70), Rgb(26, 26, 26)];

/// The colours of a palette, in order.
pub fn palette_colours(p: &Palette) -> &[Rgb] {
    match p {
        Palette::OkabeIto => &OKABE_ITO,
        Palette::TolBright => &TOL_BRIGHT,
        Palette::HighContrast => &HIGH_CONTRAST,
        Palette::Greys => &GREYS,
        Palette::Custom(v) => v,
    }
}

/// The grey `k` %K as `#vvvvvv` with `v = round(255·(1 − k/100))`.
pub fn grey_k(k: f64) -> Rgb {
    let v = libm::round(255.0 * (1.0 - k.clamp(0.0, 100.0) / 100.0)) as u8;
    Rgb(v, v, v)
}

fn pick(colours: &[Rgb], i: usize) -> Rgba {
    if colours.is_empty() { Rgba::BLACK } else { colours[i % colours.len()].opaque() }
}

/// The strand-crossing graph: neighbours per Strand (self-crossings ignored).
fn adjacency(scene: &Scene) -> Vec<BTreeSet<usize>> {
    let n = scene.strands.len();
    let mut adj = vec![BTreeSet::new(); n];
    for c in &scene.crossings {
        let (a, b) = (c.over as usize, c.under as usize);
        if a != b && a < n && b < n {
            adj[a].insert(b);
            adj[b].insert(a);
        }
    }
    adj
}

/// Palette index per Strand such that Strands that cross differ:
/// Welsh–Powell greedy colouring of each braid (connected component of the
/// strand-crossing graph), components in order of their smallest Strand index,
/// each restarting from index 0. Indices may exceed the palette length; callers
/// wrap them and report [`Warning::PaletteExhausted`].
pub fn colour_per_braid(scene: &Scene, palette: &Palette) -> BTreeMap<u32, usize> {
    let _ = palette; // the greedy order does not depend on the palette; wrapping is the caller's
    let adj = adjacency(scene);
    let n = adj.len();
    let mut out = BTreeMap::new();
    let mut seen = vec![false; n];
    for start in 0..n {
        if seen[start] {
            continue;
        }
        // Collect the component.
        let mut comp = Vec::new();
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(v) = stack.pop() {
            comp.push(v);
            for &u in &adj[v] {
                if !seen[u] {
                    seen[u] = true;
                    stack.push(u);
                }
            }
        }
        comp.sort_by_key(|&v| (core::cmp::Reverse(adj[v].len()), v));
        let mut colour: BTreeMap<usize, usize> = BTreeMap::new();
        for &v in &comp {
            let used: BTreeSet<usize> = adj[v].iter().filter_map(|u| colour.get(u).copied()).collect();
            let c = (0..).find(|i| !used.contains(i)).unwrap_or(0);
            colour.insert(v, c);
        }
        for (v, c) in colour {
            out.insert(v as u32, c);
        }
    }
    out
}

/// Resolves a Colouring to one colour per Strand (index = Strand index), with
/// PaletteExhausted and OrphanOverride warnings. `Region` colouring returns its
/// `strands` colour for every Strand.
pub fn resolve_colours(scene: &Scene, colouring: &Colouring, palette: &Palette) -> (Vec<Rgba>, Vec<Warning>) {
    let n = scene.strands.len();
    let colours = palette_colours(palette);
    let mut warnings = Vec::new();
    let keys: Vec<String> = scene.strands.iter().map(|s| s.fingerprint.to_string()).collect();
    let orphans = |map: &BTreeMap<String, Rgba>, warnings: &mut Vec<Warning>| {
        for k in map.keys() {
            if !keys.contains(k) {
                warnings.push(Warning::OrphanOverride { key: k.clone() });
            }
        }
    };
    let out = match colouring {
        Colouring::Single(c) => vec![*c; n],
        Colouring::PerStrand { overrides } => {
            let mut v: Vec<Rgba> = (0..n).map(|i| pick(colours, i)).collect();
            let defaulted = (0..n).filter(|i| !overrides.contains_key(&keys[*i])).count();
            if defaulted > colours.len() {
                warnings.push(Warning::PaletteExhausted { needed: defaulted, available: colours.len() });
            }
            for (i, k) in keys.iter().enumerate() {
                if let Some(c) = overrides.get(k) {
                    v[i] = *c;
                }
            }
            orphans(overrides, &mut warnings);
            v
        }
        Colouring::PerBraid => {
            let idx = colour_per_braid(scene, palette);
            let needed = idx.values().map(|i| i + 1).max().unwrap_or(0);
            if needed > colours.len() {
                warnings.push(Warning::PaletteExhausted { needed, available: colours.len() });
            }
            (0..n).map(|i| pick(colours, idx.get(&(i as u32)).copied().unwrap_or(0))).collect()
        }
        Colouring::Region { strands, .. } => vec![*strands; n],
        Colouring::Custom { map, fallback } => {
            orphans(map, &mut warnings);
            keys.iter().map(|k| map.get(k).copied().unwrap_or(*fallback)).collect()
        }
    };
    (out, warnings)
}

fn channel(c: u8) -> f64 {
    let s = f64::from(c) / 255.0;
    if s <= 0.039_28 { s / 12.92 } else { libm::pow((s + 0.055) / 1.055, 2.4) }
}

fn luminance(c: Rgb) -> f64 {
    0.2126 * channel(c.0) + 0.7152 * channel(c.1) + 0.0722 * channel(c.2)
}

/// WCAG 2.x contrast ratio `(L1 + 0.05)/(L2 + 0.05)`, `L1 ≥ L2`; 1.0 to 21.0.
pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Every distinct colour against the background; pairs below `min` (3.0 for
/// non-text contrast, WCAG 1.4.11) become [`Warning::LowContrast`].
pub fn check_contrast(colours: &[Rgba], background: Rgba, min: f64) -> Vec<Warning> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for c in colours {
        if !seen.insert(c.rgb()) {
            continue;
        }
        let ratio = contrast_ratio(c.rgb(), background.rgb());
        if ratio < min {
            out.push(Warning::LowContrast { a: c.rgb(), b: background.rgb(), ratio });
        }
    }
    out
}

/// Pairs of crossing Strands whose colours are below `min` (PerBraid check).
pub(crate) fn check_crossing_contrast(scene: &Scene, colours: &[Rgba], min: f64) -> Vec<Warning> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (a, nb) in adjacency(scene).iter().enumerate() {
        for &b in nb {
            let (ca, cb) = (colours[a].rgb(), colours[b].rgb());
            let key = if ca <= cb { (ca, cb) } else { (cb, ca) };
            if a < b && seen.insert(key) {
                let ratio = contrast_ratio(ca, cb);
                if ratio < min {
                    out.push(Warning::LowContrast { a: key.0, b: key.1, ratio });
                }
            }
        }
    }
    out
}
