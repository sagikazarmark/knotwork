//! CRC-32 (IEEE 802.3, reflected) — what ZIP (3MF) and PNG chunks use —
//! through `crc32fast` (table-driven, SIMD with `std`; `no_std` without).

/// CRC-32 of `data` (IEEE 802.3, reflected; `crc32(b"123456789") = 0xCBF43926`).
#[cfg(feature = "mesh")]
pub(crate) fn crc32(data: &[u8]) -> u32 {
    crc32fast::hash(data)
}

/// CRC-32 over the concatenation of `parts` (a PNG chunk's type and data).
pub(crate) fn crc32_parts(parts: &[&[u8]]) -> u32 {
    let mut h = crc32fast::Hasher::new();
    for data in parts {
        h.update(data);
    }
    h.finalize()
}
