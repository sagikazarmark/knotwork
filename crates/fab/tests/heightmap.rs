//! S3: CNC heightmap PNG.
#![cfg(feature = "png")]

mod common;

use knotwork_fab::{
    BitDepth, CncSpec, Error, ExportSettings, Format, Heightmap, HeightmapSpec, RibbonProfile, cnc_centrelines, export,
    heightmap, heightmap_png, shipped_profile, stop_half_length,
};
use knotwork_geom::kurbo::{ParamCurve, ParamCurveArclen, Point};
use knotwork_geom::{GeometryMode, Purpose, Scene};

fn cnc_scene(d: &knotwork_core::Design) -> Scene {
    common::scene(d, Purpose::Cnc, Some(GeometryMode::True))
}

fn at(map: &Heightmap, p: Point) -> f64 {
    let (x, y) = map.pixel_of(p).expect("inside the image");
    map.height(x, y)
}

/// Points on each under Pass of a Crossing, 0.3 mm into the kept piece past
/// the Gap boundary, and a point inside the Gap.
fn probes(s: &Scene, c: &knotwork_geom::CrossingInfo) -> (Vec<Point>, Vec<Point>) {
    let spec0 = CncSpec { stop_mm: Some(0.0), ..CncSpec::default() };
    let h = stop_half_length(s, &spec0, c);
    let o: f64 = s.outline_mm.iter().sum();
    let sin = (0.5 * s.width_mm + s.gap_mm + o) / h;
    let mut under = Vec::new();
    let mut gap = Vec::new();
    for p in cnc_centrelines(s, &spec0) {
        let segs: Vec<_> = p.segments().collect();
        for (seg, start) in [(segs[0], true), (segs[segs.len() - 1], false)] {
            let e = if start { seg.start() } else { seg.end() };
            let dir = (e - c.at).normalize();
            if (e.distance(c.at) - h).abs() > 0.05 * h || dir.cross(c.over_tangent).abs() < 0.5 {
                continue;
            }
            let t = (0.3 / seg.arclen(1e-6)).min(1.0);
            under.push(seg.eval(if start { t } else { 1.0 - t }));
            // Inside the Gap: between the over ribbon's edge and the cut end.
            gap.push(c.at + dir * ((0.5 * s.width_mm + o + 0.5 * s.gap_mm) / sin));
        }
    }
    (under, gap)
}

/// Over above under at every Crossing, the Gap and the Regions at 0, the
/// margin at 0 — for a multi-Strand plait, a one-Strand plait (every Crossing
/// a self-crossing) and an asymmetric Design; with the default Gap (the
/// visible under end lies near the midpoint between Crossings, so it is
/// already half-way up) and a narrow one (the under end sits near its floor).
#[test]
fn over_above_under_background_zero() {
    let narrow = knotwork_geom::Style { gap: knotwork_geom::Quantity::mm(0.3), ..Default::default() };
    for (d, style) in [
        (common::plait(3, 3), knotwork_geom::Style::default()),
        (common::plait(2, 3), knotwork_geom::Style::default()),
        (common::breaks_5x7(), knotwork_geom::Style::default()),
        (common::plait(3, 3), narrow.clone()),
        (common::plait(2, 3), narrow.clone()),
    ] {
        let knot = d.weave().unwrap();
        let opts = knotwork_geom::LayoutOptions { mode: Some(GeometryMode::True), ..Default::default() };
        let s = knotwork_geom::layout(&knot, &d, &style, Purpose::Cnc, &opts).unwrap();
        let narrow_gap = s.gap_mm < 0.5;
        let map = heightmap(&s, &HeightmapSpec::default()).unwrap();
        let w = s.width_mm;
        let (base, hw) = (0.5 * w, 0.5 * w);
        assert!((map.max_height_mm - (base + hw)).abs() < 1e-12);
        for c in &s.crossings {
            let over = at(&map, c.at);
            assert!((over - (base + hw)).abs() < 0.02 * hw, "crossing {}: over at {over}", c.index);
            let (under, gap) = probes(&s, c);
            assert_eq!(under.len(), 2, "crossing {}: two under probes", c.index);
            for u in under {
                let hu = at(&map, u);
                assert!(hu >= base - 1e-6 && hu < over - 0.2 * hw, "crossing {}: under {hu} vs over {over}", c.index);
                if narrow_gap {
                    assert!(hu - base < 0.15 * hw, "under near its floor: {hu}");
                }
            }
            for g in gap {
                assert_eq!(at(&map, g), 0.0, "crossing {}: the Gap is background at {g:?}", c.index);
            }
        }
        // Region representative points that are clear of every ribbon (a
        // Region merged across a Wall may have its point on a Strand).
        let lines: Vec<Vec<Point>> = s
            .items
            .iter()
            .filter(|i| i.role == knotwork_geom::Role::Centreline)
            .map(|i| knotwork_geom::flatten(&i.path, 0.02))
            .collect();
        let clear = |p: Point| lines.iter().flatten().all(|q| q.distance(p) > 0.5 * w + 0.3);
        let mut checked = 0;
        for r in s.regions.iter().filter(|r| !r.outer && clear(r.centroid)) {
            assert_eq!(at(&map, r.centroid), 0.0, "Region {} is background", r.index);
            checked += 1;
        }
        assert!(checked > 0);
        assert_eq!(map.height(0, 0), 0.0, "margin");
        assert_eq!(map.level(0, 0), 0);
        let max = map.heights.iter().copied().fold(0f32, f32::max);
        assert!(f64::from(max) <= map.max_height_mm + 1e-6, "nothing above white");
    }
}

/// The 16-bit PNG decodes to the levels, carries pHYs in pixels per metre
/// and the scale text; 8-bit on request; deterministic.
#[test]
fn png_levels_phys_and_text() {
    let s = cnc_scene(&common::plait(3, 3));
    let spec = HeightmapSpec { px_per_mm: 8.0, ..HeightmapSpec::default() };
    let map = heightmap(&s, &spec).unwrap();
    let bytes = heightmap_png(&map);
    assert_eq!(bytes, heightmap_png(&heightmap(&s, &spec).unwrap()), "deterministic");
    let dec = png::Decoder::new(std::io::Cursor::new(&bytes));
    let mut r = dec.read_info().unwrap();
    let info = r.info();
    assert_eq!((info.width, info.height), (map.width_px, map.height_px));
    assert_eq!(info.bit_depth, png::BitDepth::Sixteen);
    assert_eq!(info.color_type, png::ColorType::Grayscale);
    let dims = info.pixel_dims.expect("pHYs");
    assert_eq!((dims.xppu, dims.yppu, dims.unit), (8000, 8000, png::Unit::Meter));
    let text = info.uncompressed_latin1_text.iter().find(|t| t.keyword == "knot:heightmap").expect("scale text");
    assert!(text.text.starts_with("px_per_mm=8 max_height_mm=3 levels=65535"), "{}", text.text);
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    r.next_frame(&mut buf).unwrap();
    let w = map.width_px as usize;
    // Every pixel, through the png crate's unfiltering (the rows carry mixed
    // filter types), is the level.
    for y in 0..map.height_px as usize {
        for x in 0..w {
            let i = 2 * (y * w + x);
            assert_eq!(
                u32::from(u16::from_be_bytes([buf[i], buf[i + 1]])),
                map.level(x as u32, y as u32),
                "({x}, {y})"
            );
        }
    }
    // The adaptive filters earn their keep: the same rows under filter None
    // alone compress to more.
    let mut unfiltered = Vec::new();
    for y in 0..map.height_px {
        unfiltered.push(0u8);
        for x in 0..map.width_px {
            unfiltered.extend_from_slice(&(map.level(x, y) as u16).to_be_bytes());
        }
    }
    let idat = bytes
        .windows(4)
        .position(|w| w == b"IDAT")
        .map(|i| u32::from_be_bytes(bytes[i - 4..i].try_into().unwrap()))
        .unwrap();
    let none = miniz_oxide::deflate::compress_to_vec_zlib(&unfiltered, 6).len();
    assert!((idat as usize) < none, "filtered IDAT {idat} B vs {none} B under None");
    let c = s.crossings[0].at;
    let (x, y) = map.pixel_of(c).unwrap();
    assert!(map.level(x, y) > 65_000, "an over Pass is near white");
    // Size: ceil((bounds + 2 × 1 mm margin) × 8).
    assert_eq!(map.width_px, ((s.bounds.width() + 2.0) * 8.0).ceil() as u32);

    let eight = heightmap(&s, &HeightmapSpec { bit_depth: BitDepth::Eight, ..spec }).unwrap();
    let mut r = png::Decoder::new(std::io::Cursor::new(heightmap_png(&eight))).read_info().unwrap();
    assert_eq!(r.info().bit_depth, png::BitDepth::Eight);
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    r.next_frame(&mut buf).unwrap();
    assert_eq!(u32::from(buf[y as usize * w + x as usize]), eight.level(x, y));
    assert!(eight.level(x, y) >= 250);
}

/// A rounded section: the centre of a ribbon stands higher than its edge,
/// the edge at `edge ×` the centre height; flat leaves them equal.
#[test]
fn rounded_profile() {
    let s = cnc_scene(&common::plait(3, 3));
    let round = heightmap(&s, &HeightmapSpec { profile: RibbonProfile::Rounded { edge: 0.5 }, ..Default::default() });
    let flat = heightmap(&s, &HeightmapSpec::default()).unwrap();
    let round = round.unwrap();
    let c = &s.crossings[0];
    // Across the over ribbon at the Crossing: the normal of the over tangent.
    let n = knotwork_geom::kurbo::Vec2::new(-c.over_tangent.y, c.over_tangent.x).normalize();
    let edge = c.at + n * (0.5 * s.width_mm - 0.15);
    let (hc, he) = (at(&round, c.at), at(&round, edge));
    assert!(hc > he + 0.2, "centre {hc} above edge {he}");
    assert!(he > 0.45 * hc, "edge about half the centre: {he} / {hc}");
    assert!((at(&flat, c.at) - at(&flat, edge)).abs() < 0.02);
    assert!(matches!(
        heightmap(&s, &HeightmapSpec { profile: RibbonProfile::Rounded { edge: 1.5 }, ..Default::default() }),
        Err(Error::InvalidSetting(_))
    ));
}

/// Through `export`: Purpose::Cnc with `Format::Png` on Carbide Create;
/// a Profile without PNG refuses; a Painted Scene is the wrong mode.
#[test]
fn export_png() {
    let s = cnc_scene(&common::breaks_5x7());
    let st = ExportSettings { format: Some(Format::Png), ..ExportSettings::default() };
    let art = export(&s, Purpose::Cnc, shipped_profile("carbide_create").unwrap(), None, &st).unwrap();
    assert_eq!(art.format, Format::Png);
    assert!(art.bytes.starts_with(b"\x89PNG"));
    assert!(art.notes.iter().any(|n| n == "fab-note-heightmap"));
    assert!(matches!(
        export(&s, Purpose::Cnc, shipped_profile("vcarve").unwrap(), None, &st),
        Err(Error::UnsupportedFormat { .. })
    ));
    let painted = common::scene(&common::plait(2, 2), Purpose::Screen, None);
    assert!(matches!(heightmap(&painted, &HeightmapSpec::default()), Err(Error::WrongGeometryMode { .. })));
    assert!(matches!(
        heightmap(&s, &HeightmapSpec { px_per_mm: 1e4, ..Default::default() }),
        Err(Error::InvalidSetting(_))
    ));
}

/// Heights are continuous along every ribbon: neighbouring ribbon pixels
/// never differ by more than a small step — also where a Strand turns a
/// corner, where geom's piece ends are not the lift's midpoints, and where
/// it loops back over its own Crossing.
#[test]
fn continuous_along_ribbons() {
    for d in [common::plait(2, 3), common::breaks_5x7()] {
        let s = cnc_scene(&d);
        let map = heightmap(&s, &HeightmapSpec { px_per_mm: 20.0, ..HeightmapSpec::default() }).unwrap();
        let mut worst: f64 = 0.0;
        for y in 0..map.height_px {
            for x in 0..map.width_px - 1 {
                let (a, b) = (map.height(x, y), map.height(x + 1, y));
                if a > 0.0 && b > 0.0 {
                    worst = worst.max((a - b).abs());
                }
            }
        }
        for y in 0..map.height_px - 1 {
            for x in 0..map.width_px {
                let (a, b) = (map.height(x, y), map.height(x, y + 1));
                if a > 0.0 && b > 0.0 {
                    worst = worst.max((a - b).abs());
                }
            }
        }
        assert!(worst < 0.03 * map.max_height_mm, "largest step {worst} mm");
    }
}
