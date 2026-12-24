//! Purpose as a snake_case string (`"transfer_sheet"`).

use serde::{Deserialize, Deserializer, Serializer};

use crate::Purpose;

const NAMES: [(Purpose, &str); 9] = [
    (Purpose::Screen, "screen"),
    (Purpose::Print, "print"),
    (Purpose::TransferSheet, "transfer_sheet"),
    (Purpose::CutStencil, "cut_stencil"),
    (Purpose::Laser, "laser"),
    (Purpose::Plotter, "plotter"),
    (Purpose::Cnc, "cnc"),
    (Purpose::Solid, "solid"),
    (Purpose::Chart, "chart"),
];

pub(crate) fn serialize<S: Serializer>(p: &Purpose, s: S) -> Result<S::Ok, S::Error> {
    let name = NAMES.iter().find(|(q, _)| q == p).map_or("screen", |(_, n)| n);
    s.serialize_str(name)
}

pub(crate) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Purpose, D::Error> {
    let s = alloc::string::String::deserialize(d)?;
    NAMES
        .iter()
        .find(|(_, n)| *n == s)
        .map(|(p, _)| *p)
        .ok_or_else(|| serde::de::Error::unknown_variant(&s, &["screen", "print", "transfer_sheet", "…"]))
}
