//! S4: Compact code v1.

use std::fs;
use std::path::Path;

use knotwork_core::{Border, Break, Cell, CompactModel, Pivot, SideSet};
use knotwork_format::compact::{ALPHABET, CompactError, decode, encode, from_url, url};
use proptest::prelude::*;

/// The sixteen Breaks of the frame example (doubled coordinates).
const FRAME_BREAKS: [(i32, i32, char); 16] = [
    (5, 4, 'h'),
    (7, 4, 'h'),
    (9, 4, 'h'),
    (11, 4, 'h'),
    (4, 5, 'v'),
    (12, 5, 'v'),
    (4, 7, 'v'),
    (12, 7, 'v'),
    (4, 9, 'v'),
    (12, 9, 'v'),
    (4, 11, 'v'),
    (12, 11, 'v'),
    (5, 12, 'h'),
    (7, 12, 'h'),
    (9, 12, 'h'),
    (11, 12, 'h'),
];

fn hole(from: u32, to: u32) -> Vec<Cell> {
    let mut v = Vec::new();
    for r in from..to {
        for c in from..to {
            v.push(Cell::new(c, r));
        }
    }
    v
}

fn plain(cols: u32, rows: u32) -> CompactModel {
    CompactModel { cols, rows, border: Border::Closed, global_flip: false, breaks: vec![], masks: vec![] }
}

#[test]
fn worked_examples() {
    assert_eq!(encode(&plain(2, 3)).unwrap(), "K10203000093");
    assert_eq!(encode(&plain(2, 2)).unwrap(), "K10202000G0");
    assert_eq!(decode("K10203000093").unwrap(), plain(2, 3));
    assert_eq!(decode("K10202000G0").unwrap(), plain(2, 2));

    // frame-8x8-n2: the sixteen Breaks plus the
    // inner 4×4 Mask (the Breaks are stored but inactive next to the hole).
    let mut breaks: Vec<(Pivot, Break)> = FRAME_BREAKS
        .iter()
        .map(|(x, y, c)| (Pivot::new(*x, *y), if *c == 'h' { Break::Horizontal } else { Break::Vertical }))
        .collect();
    breaks.sort();
    let m = CompactModel { breaks, masks: hole(2, 6), ..plain(8, 8) };
    let code = encode(&m).unwrap();
    assert_eq!(code.len(), 60);
    assert_eq!(code, "K10808200000000D9620006200062000620D9000000000003RF1W7G000R2");
    assert_eq!(decode(&code).unwrap(), m);
    assert_eq!(knotwork_core::Design::from_compact(&m).unwrap().compact_model().unwrap(), m);
}

#[test]
fn sizes_match_the_spec() {
    for ((c, r), len) in [((5, 7), 29), ((16, 16), 169), ((20, 20), 263), ((64, 64), 2697)] {
        assert_eq!(encode(&plain(c, r)).unwrap().len(), len, "{c}×{r}");
    }
}

#[test]
fn lenient_decoding() {
    let code = "K10808200000000D9620006200062000620D9000000000003RF1W7G000R2";
    let model = decode(code).unwrap();
    assert_eq!(decode(&code.to_lowercase()).unwrap(), model);
    let grouped: String =
        code.as_bytes().chunks(4).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join("-");
    assert_eq!(decode(&grouped).unwrap(), model);
    let spaced = format!("  {}\n{} \t", &code[..30], &code[30..]);
    assert_eq!(decode(&spaced).unwrap(), model);
    // i/l read as 1 and o as 0.
    assert_eq!(decode("Ki02o3000093").unwrap(), plain(2, 3));
    assert_eq!(decode("kL0203OOO093").unwrap(), plain(2, 3));
}

#[test]
fn decode_errors_report_positions() {
    assert_eq!(decode("X10203000093"), Err(CompactError::BadMagic));
    assert_eq!(decode("K20203000093"), Err(CompactError::UnsupportedVersion('2')));
    assert_eq!(decode("K1-02U3000093"), Err(CompactError::BadChar { index: 5, ch: 'U' }));
    assert_eq!(decode("K10203000"), Err(CompactError::BadLength { expected: 12, found: 9 }));
    assert_eq!(decode("K1020"), Err(CompactError::BadLength { expected: 9, found: 5 }));
    assert!(matches!(decode("K1020300009"), Err(CompactError::BadLength { expected: 12, found: 11 })));
    assert_eq!(decode("K10003000093"), Err(CompactError::SizeOutOfRange));
    assert_eq!(decode("K12103000093"), Err(CompactError::SizeOutOfRange));
    assert_eq!(decode("K10203800093"), Err(CompactError::ReservedFlags));
    assert_eq!(decode("K10203000V93"), Err(CompactError::InvalidBody { index: 9 }));
    // Last body character: 7 trits used of 9, so the last two must be 0.
    assert_eq!(decode("K10203000193"), Err(CompactError::InvalidBody { index: 9 }));
    assert!(matches!(decode("K10203000094"), Err(CompactError::Checksum { .. })));
    assert_eq!(from_url(&url("K10203000093", "https://studio.knotwork.cc/")), Some("K10203000093"));
}

#[test]
fn encode_rejects_what_v1_cannot_carry() {
    assert_eq!(encode(&plain(65, 2)), Err(CompactError::SizeOutOfRange));
    let m = CompactModel { breaks: vec![(Pivot::new(0, 1), Break::Horizontal)], ..plain(2, 2) };
    assert!(matches!(encode(&m), Err(CompactError::InvalidModel(_))));
}

/// Every single-character substitution of every fixture code must be rejected.
#[test]
fn single_substitutions_are_rejected() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/fixtures/1.0.0");
    let mut codes = vec![];
    for e in fs::read_dir(root).unwrap() {
        let p = e.unwrap().path().join("fixture.compact.txt");
        if p.exists() {
            codes.push(fs::read_to_string(p).unwrap().trim().to_owned());
        }
    }
    codes.sort();
    codes.dedup();
    assert!(codes.len() >= 10);
    let mut tried = 0;
    let mut escaped = vec![];
    for code in &codes {
        for i in 0..code.len() {
            for &c in ALPHABET {
                if code.as_bytes()[i] == c {
                    continue;
                }
                let mut s = code.clone().into_bytes();
                s[i] = c;
                let s = String::from_utf8(s).unwrap();
                tried += 1;
                if decode(&s).is_ok() {
                    escaped.push(s);
                }
            }
        }
    }
    // The v1 check is CRC-32 & 0x3FF, which detects a random corruption
    // with probability 1023/1024 but guarantees nothing for single-character
    // slips. Over this corpus exactly two substitutions — both in the 263-char
    // `plait-20x20` code, both body characters — keep the checksum and decode to a
    // different Grid. Everything else is rejected. The list is pinned so that any
    // change to the codec or corpus is noticed; adopting an ISO 7064-style check
    // would make it empty.
    let plait20 = codes.iter().find(|c| c.starts_with("K10M0M")).unwrap();
    let known: Vec<String> = [(96, b'C'), (160, b'6')]
        .iter()
        .map(|(i, c)| {
            let mut s = plait20.clone().into_bytes();
            s[*i] = *c;
            String::from_utf8(s).unwrap()
        })
        .collect();
    assert_eq!(escaped, known, "{} of {tried} substitutions decoded", escaped.len());
    // Every fixture (and every code shorter than 100 characters) is
    // fully protected.
    for code in codes.iter().filter(|c| c.len() < 100) {
        assert!(!escaped.iter().any(|e| e.len() == code.len() && e[..6] == code[..6]));
    }
}

fn model() -> impl Strategy<Value = CompactModel> {
    (1..=64u32, 1..=64u32, any::<bool>(), 0..17u8, any::<u64>())
        .prop_flat_map(|(cols, rows, flip, border, seed)| {
            let n = (2 * cols * rows - cols - rows) as usize;
            let cells = (cols * rows) as usize;
            (
                Just((cols, rows, flip, border, seed)),
                proptest::collection::vec(0..3u8, n),
                proptest::collection::vec(proptest::bool::weighted(0.15), cells),
            )
        })
        .prop_map(|((cols, rows, flip, border, _), trits, mask)| {
            let (w, h) = (2 * cols as i32, 2 * rows as i32);
            let pivots =
                (1..h).flat_map(move |y| (1..w).filter(move |x| (x + y) % 2 == 1).map(move |x| Pivot::new(x, y)));
            let breaks = pivots
                .zip(trits)
                .filter_map(|(p, t)| match t {
                    1 => Some((p, Break::Horizontal)),
                    2 => Some((p, Break::Vertical)),
                    _ => None,
                })
                .collect();
            let masks = (0..cols * rows).filter(|i| mask[*i as usize]).map(|i| Cell::new(i % cols, i / cols)).collect();
            CompactModel {
                cols,
                rows,
                border: if border == 16 { Border::Closed } else { Border::Open { sides: SideSet(border) } },
                global_flip: flip,
                breaks,
                masks,
            }
        })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 128, ..ProptestConfig::default() })]

    #[test]
    fn round_trip(m in model()) {
        let code = encode(&m).unwrap();
        prop_assert!(code.bytes().all(|b| ALPHABET.contains(&b)));
        prop_assert_eq!(decode(&code).unwrap(), m.clone());
        prop_assert_eq!(decode(&code.to_lowercase()).unwrap(), m);
    }
}
