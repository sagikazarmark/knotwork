//! J. Romilly Allen's eight elementary knots as Grid strips, shared by
//! `gen_default_pack` (Templates `knot.allen.1` … `8`) and `gen_fixtures`
//! (`allen-3`, `allen-6`).
//!
//! Doubled coordinates, origin top-left. Nos. 3–8 sit on a 2-row (4-cord) strip:
//! mid-row Pivots `(odd, 2)`, within-row Pivots `(even, 1)` and `(even, 3)`.
//! Each repeat starts one cell in (the Break at `(3, 2)`), so the strip ends
//! with the same plait on both sides. Nos. 1–2 sit on a 1½-row (3-cord) strip:
//! upper crossings at `(even, 1)`, lower ones at `(odd, 2)`.

#![allow(dead_code)]

use knotwork_core::{Break, Design, GridSource, Half, Pivot};

/// One elementary knot.
pub struct Allen {
    /// 1 ..= 8.
    pub n: u32,
    /// The strip.
    pub design: Design,
    /// Repeat length in cells.
    pub repeat: u32,
    /// True when Break positions were read from Allen's figures (or assumed)
    /// rather than fixed by his words; verify against the plates.
    pub unverified: bool,
    /// Allen's derivation and our placement.
    pub notes: &'static str,
    /// Pages of Allen 1904.
    pub pages: &'static str,
}

fn strip(cols: u32, rows: Half, breaks: &[(i32, i32, Break)]) -> Design {
    let mut g = GridSource::with_rows(cols, rows);
    for (x, y, b) in breaks {
        g.breaks.insert(Pivot::new(*x, *y), *b);
    }
    Design::grid(g)
}

/// `count` Breaks `b` at `(start + step·k, y)`.
fn run(start: i32, step: i32, count: i32, y: i32, b: Break) -> Vec<(i32, i32, Break)> {
    (0..count).map(|k| (start + step * k, y, b)).collect()
}

const H: Break = Break::Horizontal;
const V: Break = Break::Vertical;

/// Allen's knot No. `n` (1 ..= 8).
pub fn allen(n: u32) -> Allen {
    let two = Half::int(2);
    let three_cord = Half::half_more(1); // 1½ rows
    // No. 3 family: 12 cells, four repeats of 3 cells; No. 6 family: 9 cells, four repeats of 2.
    let no3 = run(3, 6, 4, 2, H);
    let no6 = run(3, 4, 4, 2, H);
    match n {
        1 => Allen {
            n,
            design: strip(12, three_cord, &run(2, 4, 6, 1, H)),
            repeat: 2,
            unverified: true,
            notes: "Allen No. 1: \"from a three-cord plait by making horizontal breaks on one side of the plait only\". \
                    A 12 × 1½ strip with a Horizontal Break on every second upper crossing (2, 1) + 4k. \
                    The side is Allen's; the spacing is assumed — verify against the plate.",
            pages: "pp. 265–266",
        },
        2 => {
            let mut b = run(2, 6, 4, 1, H);
            b.extend(run(5, 6, 4, 2, H));
            Allen {
                n,
                design: strip(12, three_cord, &b),
                repeat: 3,
                unverified: true,
                notes: "Allen No. 2: \"by making horizontal breaks alternately on one side and the other\". \
                        A 12 × 1½ strip: upper Breaks at (2, 1) + 6k, lower ones at (5, 2) + 6k. \
                        The alternation is Allen's; the spacing is assumed — verify against the plate.",
                pages: "pp. 265–266",
            }
        }
        3 => Allen {
            n,
            design: strip(12, two, &no3),
            repeat: 3,
            unverified: false,
            notes: "Allen No. 3: \"from a four-cord plait by making horizontal breaks in the middle of the plait\", \
                    leaving \"two crossing-points of the cords between each break\" (p. 272). \
                    A 12 × 2 strip with Horizontal Breaks at the mid-row Pivots (3, 2) + 6k (Wall-across). \
                    A double row uses 8 cords (rows = 4); placed horizontally the knot comes from 6 cords.",
            pages: "pp. 265–272",
        },
        4 => {
            let mut b = no3.clone();
            b.extend(run(4, 6, 4, 1, H));
            Allen {
                n,
                design: strip(12, two, &b),
                repeat: 3,
                unverified: true,
                notes: "Allen No. 4: \"from No. 3 by making a horizontal break at A\". \
                        No. 3 plus Horizontal Breaks at A = (4, 1) + 6k (Wall-along). \
                        Position A is read from Allen's figure, not his words — verify against the plate.",
                pages: "pp. 265–273",
            }
        }
        5 => {
            let mut b = no3.clone();
            b.extend(run(4, 6, 4, 1, H));
            b.extend(run(6, 6, 3, 1, V));
            b.extend(run(6, 6, 3, 3, V));
            Allen {
                n,
                design: strip(12, two, &b),
                repeat: 3,
                unverified: true,
                notes: "Allen No. 5: \"from No. 4 by making a vertical break at B and C\". \
                        No. 4 plus Vertical Breaks at B = (6, 1) + 6k and C = (6, 3) + 6k between repeats. \
                        Positions B and C are read from Allen's figure — verify against the plate.",
                pages: "pp. 265–273",
            }
        }
        6 => Allen {
            n,
            design: strip(9, two, &no6),
            repeat: 2,
            unverified: false,
            notes: "Allen No. 6: like No. 3 \"but closer together\" — one crossing point between Breaks. \
                    A 9 × 2 strip with Horizontal Breaks at the mid-row Pivots (3, 2) + 4k (Wall-across).",
            pages: "pp. 265–270",
        },
        7 => {
            let mut b = no6.clone();
            b.extend(run(4, 4, 4, 1, V));
            Allen {
                n,
                design: strip(9, two, &b),
                repeat: 2,
                unverified: true,
                notes: "Allen No. 7, the \"spiral knot\" (p. 270): \"from No. 6 by making a vertical break at B\". \
                        No. 6 plus Vertical Breaks at B = (4, 1) + 4k. \
                        Position B is read from Allen's figure — verify against the plate.",
                pages: "pp. 265–270",
            }
        }
        8 => {
            let mut b = no6.clone();
            b.extend(run(4, 4, 4, 1, V));
            b.extend(run(4, 4, 4, 3, V));
            Allen {
                n,
                design: strip(9, two, &b),
                repeat: 2,
                unverified: true,
                notes: "Allen No. 8: \"from No. 6 by making vertical breaks at B and C\". \
                        No. 6 plus Vertical Breaks at B = (4, 1) + 4k and C = (4, 3) + 4k. \
                        Positions B and C are read from Allen's figure — verify against the plate.",
                pages: "pp. 265–270",
            }
        }
        _ => panic!("Allen's elementary knots are numbered 1 to 8"),
    }
}

/// The citation written into each Template's `meta.citation`.
pub fn citation(a: &Allen) -> String {
    format!(
        "J. Romilly Allen, Celtic Art in Pagan and Christian Times (London: Methuen, 1904), {}: the eight elementary knots",
        a.pages
    )
}
