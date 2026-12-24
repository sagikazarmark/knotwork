//! 3MF writer: a ZIP package with stored
//! (uncompressed) entries in a fixed order and a fixed timestamp
//! (1980-01-01 00:00), so the bytes depend on the mesh and metadata only. Parts:
//! `[Content_Types].xml`, `_rels/.rels`, `3D/3dmodel.model`
//! (`<model unit="millimeter">`) and, with an embedding payload, the Document
//! at `/Metadata/knot.json` with a MustPreserve relationship
//! (`EmbedSlot::ThreeMfMustPreservePart`).

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use knotwork_geom::format_number;

use crate::Error;
use crate::crc::crc32;
use crate::mesh::{EmbeddingPayload, MESH_DECIMALS, Mesh, MeshMeta};

/// The 3MF core namespace.
pub const NS_3MF_CORE: &str = "http://schemas.microsoft.com/3dmanufacturing/core/2015/02";
/// Knotwork's vendor namespace for `knot:` metadata.
pub const NS_KNOT: &str = "https://github.com/sagikazarmark/knotwork/ns/3mf/1";
/// The part the embedded Document is stored at.
pub const EMBED_PART: &str = "Metadata/knot.json";

const REL_MODEL: &str = "http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel";
const REL_MUST_PRESERVE: &str = "http://schemas.openxmlformats.org/package/2006/relationships/mustpreserve";

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            c if (c as u32) < 0x20 && !matches!(c, '\n' | '\t' | '\r') => o.push(' '),
            c => o.push(c),
        }
    }
    o
}

/// The `3D/3dmodel.model` XML.
pub fn model_xml(mesh: &Mesh, meta: &MeshMeta) -> String {
    let mut s = String::with_capacity(64 * (mesh.vertices.len() + mesh.triangles.len()) + 1024);
    s.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let _ =
        writeln!(s, "<model unit=\"millimeter\" xml:lang=\"en-US\" xmlns=\"{NS_3MF_CORE}\" xmlns:knot=\"{NS_KNOT}\">");
    let app = meta.application.clone().unwrap_or_else(|| alloc::format!("Knotwork {}", env!("CARGO_PKG_VERSION")));
    let mut md = |name: &str, value: &str| {
        let _ = writeln!(s, " <metadata name=\"{}\">{}</metadata>", esc(name), esc(value));
    };
    md("Title", &meta.title);
    if let Some(d) = &meta.designer {
        md("Designer", d);
    }
    if let Some(d) = &meta.description {
        md("Description", d);
    }
    if let Some(d) = &meta.creation_date {
        md("CreationDate", d);
    }
    md("Application", &app);
    for (k, v) in &meta.vendor {
        md(&alloc::format!("knot:{k}"), v);
    }
    s.push_str(" <resources>\n");
    let name = if meta.title.is_empty() { "knot" } else { &meta.title };
    let _ = writeln!(s, "  <object id=\"1\" type=\"model\" name=\"{}\">", esc(name));
    s.push_str("   <mesh>\n    <vertices>\n");
    for v in &mesh.vertices {
        let _ = writeln!(
            s,
            "     <vertex x=\"{}\" y=\"{}\" z=\"{}\"/>",
            format_number(v[0], MESH_DECIMALS),
            format_number(v[1], MESH_DECIMALS),
            format_number(v[2], MESH_DECIMALS)
        );
    }
    s.push_str("    </vertices>\n    <triangles>\n");
    for t in &mesh.triangles {
        let _ = writeln!(s, "     <triangle v1=\"{}\" v2=\"{}\" v3=\"{}\"/>", t[0], t[1], t[2]);
    }
    s.push_str("    </triangles>\n   </mesh>\n  </object>\n </resources>\n");
    s.push_str(" <build>\n  <item objectid=\"1\"/>\n </build>\n</model>\n");
    s
}

/// A 3MF package of one mesh object. `Err` only for a
/// mesh with non-finite coordinates or an index out of range.
pub fn mesh_3mf(mesh: &Mesh, meta: &MeshMeta, embedding: Option<&EmbeddingPayload>) -> Result<Vec<u8>, Error> {
    if mesh.vertices.iter().flatten().any(|c| !c.is_finite()) {
        return Err(Error::InvalidGeometry("non-finite mesh vertex"));
    }
    let nv = mesh.vertices.len();
    if mesh.triangles.iter().flatten().any(|&i| i as usize >= nv) {
        return Err(Error::InvalidGeometry("mesh triangle index out of range"));
    }
    let mut types = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\n \
<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n \
<Default Extension=\"model\" ContentType=\"application/vnd.ms-package.3dmanufacturing-3dmodel+xml\"/>\n",
    );
    let mut rels = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n",
    );
    let _ = writeln!(rels, " <Relationship Target=\"/3D/3dmodel.model\" Id=\"rel0\" Type=\"{REL_MODEL}\"/>");
    if let Some(e) = embedding {
        let _ = writeln!(types, " <Override PartName=\"/{EMBED_PART}\" ContentType=\"{}\"/>", esc(&e.mime));
        let _ = writeln!(rels, " <Relationship Target=\"/{EMBED_PART}\" Id=\"rel1\" Type=\"{REL_MUST_PRESERVE}\"/>");
    }
    types.push_str("</Types>\n");
    rels.push_str("</Relationships>\n");
    let model = model_xml(mesh, meta);
    let mut zip = Zip::default();
    zip.add("[Content_Types].xml", types.as_bytes());
    zip.add("_rels/.rels", rels.as_bytes());
    zip.add("3D/3dmodel.model", model.as_bytes());
    if let Some(e) = embedding {
        zip.add(EMBED_PART, &e.bytes);
    }
    Ok(zip.finish())
}

/// A minimal ZIP writer: stored entries, DOS time 1980-01-01 00:00.
#[derive(Default)]
struct Zip {
    out: Vec<u8>,
    central: Vec<u8>,
    count: u16,
}

const DOS_TIME: u16 = 0;
const DOS_DATE: u16 = (1 << 5) | 1; // 1980-01-01

impl Zip {
    fn add(&mut self, name: &str, data: &[u8]) {
        let crc = crc32(data);
        let offset = self.out.len() as u32;
        let size = data.len() as u32;
        let n = name.len() as u16;
        let o = &mut self.out;
        o.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        o.extend_from_slice(&20u16.to_le_bytes()); // version needed
        o.extend_from_slice(&0u16.to_le_bytes()); // flags
        o.extend_from_slice(&0u16.to_le_bytes()); // stored
        o.extend_from_slice(&DOS_TIME.to_le_bytes());
        o.extend_from_slice(&DOS_DATE.to_le_bytes());
        o.extend_from_slice(&crc.to_le_bytes());
        o.extend_from_slice(&size.to_le_bytes());
        o.extend_from_slice(&size.to_le_bytes());
        o.extend_from_slice(&n.to_le_bytes());
        o.extend_from_slice(&0u16.to_le_bytes()); // extra
        o.extend_from_slice(name.as_bytes());
        o.extend_from_slice(data);
        let c = &mut self.central;
        c.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        c.extend_from_slice(&20u16.to_le_bytes()); // made by
        c.extend_from_slice(&20u16.to_le_bytes()); // needed
        c.extend_from_slice(&0u16.to_le_bytes());
        c.extend_from_slice(&0u16.to_le_bytes());
        c.extend_from_slice(&DOS_TIME.to_le_bytes());
        c.extend_from_slice(&DOS_DATE.to_le_bytes());
        c.extend_from_slice(&crc.to_le_bytes());
        c.extend_from_slice(&size.to_le_bytes());
        c.extend_from_slice(&size.to_le_bytes());
        c.extend_from_slice(&n.to_le_bytes());
        c.extend_from_slice(&0u16.to_le_bytes()); // extra
        c.extend_from_slice(&0u16.to_le_bytes()); // comment
        c.extend_from_slice(&0u16.to_le_bytes()); // disk
        c.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        c.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        c.extend_from_slice(&offset.to_le_bytes());
        c.extend_from_slice(name.as_bytes());
        self.count += 1;
    }

    fn finish(mut self) -> Vec<u8> {
        let cd_offset = self.out.len() as u32;
        let cd_size = self.central.len() as u32;
        self.out.extend_from_slice(&self.central);
        let o = &mut self.out;
        o.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        o.extend_from_slice(&0u16.to_le_bytes());
        o.extend_from_slice(&0u16.to_le_bytes());
        o.extend_from_slice(&self.count.to_le_bytes());
        o.extend_from_slice(&self.count.to_le_bytes());
        o.extend_from_slice(&cd_size.to_le_bytes());
        o.extend_from_slice(&cd_offset.to_le_bytes());
        o.extend_from_slice(&0u16.to_le_bytes());
        self.out
    }
}

/// Reads the stored entries of a ZIP written by [`mesh_3mf`] (names and
/// bytes, in order), checking each CRC; `None` for anything else. For tests
/// and the CLI's self-check.
pub fn read_stored_zip(bytes: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
    let mut out = Vec::new();
    let mut i = 0usize;
    let u16_at = |i: usize| -> Option<u16> { Some(u16::from_le_bytes(bytes.get(i..i + 2)?.try_into().ok()?)) };
    let u32_at = |i: usize| -> Option<u32> { Some(u32::from_le_bytes(bytes.get(i..i + 4)?.try_into().ok()?)) };
    while u32_at(i)? == 0x0403_4b50 {
        if u16_at(i + 8)? != 0 {
            return None;
        }
        let crc = u32_at(i + 14)?;
        let size = u32_at(i + 18)? as usize;
        let n = u16_at(i + 26)? as usize;
        let extra = u16_at(i + 28)? as usize;
        let name = String::from_utf8(bytes.get(i + 30..i + 30 + n)?.to_vec()).ok()?;
        let start = i + 30 + n + extra;
        let data = bytes.get(start..start + size)?.to_vec();
        if crc32(&data) != crc {
            return None;
        }
        out.push((name, data));
        i = start + size;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_of_known_strings() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }
}
