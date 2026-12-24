//! QR codes for share links.

use qrcode::{Color, EcLevel, QrCode};

use crate::types::{Error, Result};

/// Quiet zone around the symbol, in modules.
pub const QR_QUIET_ZONE: usize = 4;
/// Pixels per module in the SVG's intrinsic `width`/`height`.
pub const QR_MODULE_PX: usize = 8;

/// Renders `url` as an SVG QR code: error correction M, a 4-module quiet zone,
/// one module per user unit (`viewBox`), 8 px per module intrinsic size,
/// `shape-rendering="crispEdges"`, black on white. Deterministic: the same
/// input always gives the same bytes. Fails with `Unsupported` when the text
/// does not fit a version-40 symbol (≈ 2.3 kB).
pub fn qr_svg(url: &str) -> Result<String> {
    let code = QrCode::with_error_correction_level(url.as_bytes(), EcLevel::M)
        .map_err(|_| Error::Unsupported("text too long for a QR code"))?;
    let w = code.width();
    let colors = code.to_colors();
    let size = w + 2 * QR_QUIET_ZONE;
    let px = size * QR_MODULE_PX;
    let mut d = String::new();
    for y in 0..w {
        let row = &colors[y * w..(y + 1) * w];
        let mut x = 0;
        while x < w {
            if row[x] == Color::Dark {
                let start = x;
                while x < w && row[x] == Color::Dark {
                    x += 1;
                }
                let len = x - start;
                d.push_str(&format!("M{} {}h{len}v1h-{len}z", start + QR_QUIET_ZONE, y + QR_QUIET_ZONE));
            } else {
                x += 1;
            }
        }
    }
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{px}\" height=\"{px}\" viewBox=\"0 0 {size} {size}\" \
         shape-rendering=\"crispEdges\"><rect width=\"{size}\" height=\"{size}\" fill=\"#fff\"/>\
         <path fill=\"#000\" d=\"{d}\"/></svg>"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rebuilds the module matrix from the path data.
    fn modules(svg: &str) -> (usize, Vec<bool>) {
        let vb = svg.split("viewBox=\"0 0 ").nth(1).unwrap();
        let size: usize = vb.split(' ').next().unwrap().parse().unwrap();
        let d = svg.split(" d=\"").nth(1).unwrap().split('"').next().unwrap();
        let mut m = vec![false; size * size];
        for cmd in d.split('M').filter(|s| !s.is_empty()) {
            let (xy, rest) = cmd.split_once('h').unwrap();
            let (x, y) = xy.split_once(' ').unwrap();
            let (x, y): (usize, usize) = (x.parse().unwrap(), y.parse().unwrap());
            let len: usize = rest.split('v').next().unwrap().parse().unwrap();
            assert_eq!(rest, format!("{len}v1h-{len}z"));
            for i in x..x + len {
                assert!(!m[y * size + i], "overlapping runs");
                m[y * size + i] = true;
            }
        }
        (size, m)
    }

    #[test]
    fn matches_the_symbol() {
        let url = "https://studio.knotwork.cc/#k=K10203000093";
        let svg = qr_svg(url).unwrap();
        let code = QrCode::with_error_correction_level(url.as_bytes(), EcLevel::M).unwrap();
        let w = code.width();
        let (size, m) = modules(&svg);
        assert_eq!(size, w + 8);
        assert!(svg.contains(&format!("width=\"{}\"", size * 8)));
        for y in 0..size {
            for x in 0..size {
                let inside = (4..4 + w).contains(&x) && (4..4 + w).contains(&y);
                let want = inside && code[(x - 4, y - 4)] == Color::Dark;
                assert_eq!(m[y * size + x], want, "module ({x},{y})");
            }
        }
        // Finder pattern: the top-left 7×7 ring is dark.
        assert!((0..7).all(|i| m[4 * size + 4 + i] && m[(4 + i) * size + 4]));
        assert_eq!(svg, qr_svg(url).unwrap(), "deterministic");
        assert_eq!(code.error_correction_level(), EcLevel::M);
    }

    #[test]
    fn long_codes_fit_and_overlong_fail() {
        // ≈ a 20×20 Grid code plus URL.
        let url = format!("{}#k=K1{}", crate::DEFAULT_SHARE_BASE, "7".repeat(261));
        let code = QrCode::with_error_correction_level(url.as_bytes(), EcLevel::M).unwrap();
        assert!(matches!(code.version(), qrcode::Version::Normal(v) if v <= 12), "{:?}", code.version());
        assert!(qr_svg(&url).is_ok());
        assert_eq!(qr_svg(&"x".repeat(5000)), Err(Error::Unsupported("text too long for a QR code")));
    }
}
