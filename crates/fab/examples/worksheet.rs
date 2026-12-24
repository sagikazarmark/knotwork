//! Writes example worksheets to `<temp>/knotwork/worksheet-*.pdf`
//! (or `$KNOTWORK_FAB_OUT`) for visual inspection:
//! `cargo run -p knotwork-fab --example worksheet`.

use std::fs;

use knotwork_core::{Break, Design, GridSource, Pivot};
use knotwork_fab::{A11yPreset, EnglishText, Level, Paper, WorksheetSpec, WorksheetText, worksheet, worksheet_set};

fn breaks_5x7() -> Design {
    let mut d = Design::grid(GridSource::new(5, 7));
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

fn main() {
    let out = std::env::var_os("KNOTWORK_FAB_OUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("knotwork"));
    fs::create_dir_all(&out).unwrap();
    let write = |name: &str, bytes: &[u8]| {
        let path = out.join(format!("worksheet-{name}.pdf"));
        fs::write(&path, bytes).unwrap();
        println!("{} ({} bytes)", path.display(), bytes.len());
    };
    let en: [&dyn WorksheetText; 1] = [&EnglishText];
    let design = breaks_5x7();
    for level in Level::ALL {
        let spec = WorksheetSpec { answer_key: true, ..WorksheetSpec::new(5, 7, level) };
        let a = worksheet(&spec, Some(&design), &en).unwrap();
        write(&format!("l{}", level.number()), &a.bytes);
    }
    let spec = WorksheetSpec { answer_key: true, a11y: A11yPreset::Dyslexia, ..WorksheetSpec::new(5, 7, Level::L2) };
    write("dyslexia", &worksheet(&spec, Some(&design), &en).unwrap().bytes);
    let spec = WorksheetSpec {
        answer_key: true,
        paper: Paper::preset("letter").unwrap(),
        pitch_mm: 15.0,
        ..WorksheetSpec::new(4, 6, Level::L3)
    };
    let set = worksheet_set(&spec.set(), None, &[&EnglishText, &EnglishText]).unwrap();
    write("set-letter", &set.bytes);
}
