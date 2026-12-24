//! Message ids for Validity and Break values shown in the status bar and the
//! canvas. The Explain panel's sentences come from knotwork-core's Fact
//! catalogue (`Knot::explain`) through [`super::explain_text`].

use knotwork_core::{Break, Validity};

/// Validity as a message id.
pub fn validity_id(v: &Validity) -> &'static str {
    match v {
        Validity::Alternating => "validity-alternating",
        Validity::NonAlternating { .. } => "validity-non-alternating",
        Validity::Open { .. } => "validity-open",
        Validity::NonAlternatingOpen { .. } => "validity-non-alternating-open",
    }
}

/// Validity as a selector key of `a11y-validity` (`alternating`, …).
pub fn validity_key(v: &Validity) -> &'static str {
    match v {
        Validity::Alternating => "alternating",
        Validity::NonAlternating { .. } => "non-alternating",
        Validity::Open { .. } => "open",
        Validity::NonAlternatingOpen { .. } => "non-alternating-open",
    }
}

/// Break as a message id (`brk-*`, lower-case form for sentences).
pub fn break_id(b: Break) -> &'static str {
    match b {
        Break::None => "brk-none",
        Break::Horizontal => "brk-horizontal",
        Break::Vertical => "brk-vertical",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::explain_text::{Focus, explain_lines};
    use crate::i18n::t;
    use knotwork_core::{Design, GridSource, Pivot};

    #[test]
    fn plait_facts_come_from_knotwork_core() {
        let d = Design::grid(GridSource::new(5, 7));
        let k = d.weave().unwrap();
        let f: Vec<String> = explain_lines(&d, &k, &[], Focus::default(), false).into_iter().map(|l| l.text).collect();
        assert!(f.iter().any(|s| s == "A plait of 5 × 7 cells has gcd(5, 7) = 1 strand."), "{f:#?}");
        assert!(f.iter().any(|s| s == "Crossings: 2·5·7 − 5 − 7 − 0 = 58."), "{f:#?}");
        assert!(f.iter().any(|s| s.starts_with("Alternating")));
        assert_eq!(t(validity_id(k.validity())), "Alternating");
    }

    #[test]
    fn parity_holds_for_wall_across_breaks() {
        let mut d = Design::grid(GridSource::new(6, 4));
        d.set_break(Pivot::new(3, 2), Break::Horizontal).unwrap();
        d.set_break(Pivot::new(6, 3), Break::Vertical).unwrap();
        let k = d.weave().unwrap();
        let f: Vec<String> = explain_lines(&d, &k, &[], Focus::default(), false).into_iter().map(|l| l.text).collect();
        let parity = f.iter().find(|s| s.starts_with("Parity check")).expect("parity fact");
        assert!(parity.contains('✓'), "{parity}");
        assert!(f.iter().any(|s| s.contains("2·6·4 − 6 − 4 − 2")), "{f:#?}");
        assert_eq!(t(break_id(Break::Vertical)), "Vertical Break");
    }
}
