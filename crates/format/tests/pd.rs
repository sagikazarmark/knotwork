//! PD code text: KnotTheory`, SnapPy, raw and the SageMath snippet.
#![cfg(feature = "import")]

use knotwork_core::{Design, EdgeRef, FreeSource, GridSource, Half, Pivot, PolarSource};
use knotwork_format::export::{PdDialect, pd_code, sage_snippet};

fn pd(d: &Design) -> knotwork_core::PdCode {
    d.weave().unwrap().pd_code().unwrap()
}

#[test]
fn dialects_print_the_same_crossings() {
    let code = pd(&Design::free(FreeSource::polygon(3, 10.0)));
    let raw = pd_code(&code, PdDialect::Raw);
    let kt = pd_code(&code, PdDialect::KnotTheory);
    let snappy = pd_code(&code, PdDialect::SnapPy);
    assert!(raw.starts_with("[[") && raw.ends_with("]]\n"), "{raw}");
    assert_eq!(raw.matches('[').count(), 1 + code.crossings.len());
    assert!(kt.starts_with("PD[X[") && kt.ends_with("]]\n"), "{kt}");
    assert_eq!(kt.matches("X[").count(), 3);
    assert_eq!(snappy, raw);
    // Same numbers in the same order.
    let digits = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
    assert_eq!(digits(&raw), digits(&kt));
    let first = code.crossings[0];
    assert!(raw.starts_with(&format!("[[{},{},{},{}]", first[0], first[1], first[2], first[3])));
}

#[test]
fn sage_snippet_has_the_spec_shape() {
    let code = pd(&Design::grid(GridSource::new(2, 2)));
    let s = sage_snippet(&code);
    let raw = pd_code(&code, PdDialect::Raw);
    assert_eq!(
        s,
        format!("L = Link({}); print(L.jones_polynomial()); print(L.number_of_components())\n", raw.trim_end())
    );
}

#[test]
fn non_alternating_and_omitted_components_are_commented() {
    let mut d = Design::grid(GridSource::new(2, 3));
    d.flips.insert(EdgeRef::Pivot(Pivot::new(2, 3)));
    let code = pd(&d);
    let kt = pd_code(&code, PdDialect::KnotTheory);
    assert!(kt.starts_with("(* Validity: Non-alternating"), "{kt}");
    assert!(sage_snippet(&code).starts_with("# Validity: Non-alternating"));
    assert!(pd_code(&code, PdDialect::SnapPy).starts_with("# Validity: Non-alternating"));
    assert!(pd_code(&code, PdDialect::Raw).starts_with("[["));

    let mut g = FreeSource::polygon(3, 10.0);
    g.add_vertex([50.0, 50.0]);
    let code = pd(&Design::free(g));
    assert!(pd_code(&code, PdDialect::SnapPy).starts_with("# 1 crossing-free unknotted component(s) omitted"));

    // Alternating knots carry no comment.
    let code = pd(&Design::polar(PolarSource::annulus(3, Half(3))));
    assert!(sage_snippet(&code).starts_with("L = Link([["));
}
