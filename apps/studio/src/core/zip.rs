//! ZIP output for the multi-file exports (layered PNGs, thermal pieces)
//! through knotwork-format's deterministic archive writer (`pack::archive`,
//! which also reads and writes `.knotpack` files). Pure.

use knotwork_format::pack::archive::{self, Method};

/// A ZIP archive with stored (uncompressed) members — PNGs do not deflate.
/// The names are generated (`01-strands.png`, `p01.png`), so the writer's
/// path checks always pass; an archive it refuses comes back empty.
pub fn write_stored_zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    archive::write(files, Method::Stored).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_files_round_trip_in_order() {
        let files: Vec<(String, Vec<u8>)> =
            (1..=3).map(|i| (format!("{i:02}-layer.png"), vec![i as u8; 10 * usize::from(i as u8)])).collect();
        let zip = write_stored_zip(&files);
        assert_eq!(archive::read(&zip).unwrap(), files);
    }
}
