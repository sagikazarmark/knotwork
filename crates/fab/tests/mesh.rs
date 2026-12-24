//! Mesh writers and checks:
//! 3MF parse-back (`unit="millimeter"`, metadata, MustPreserve part, counts),
//! binary STL counts and normals, OBJ, and an independent manifold checker
//! that reads the written bytes.
#![cfg(feature = "mesh")]

#[path = "common/meshcheck.rs"]
mod meshcheck;

use knotwork_fab::{
    EMBED_PART, EmbeddingPayload, Mesh, MeshMeta, manifold_check, mesh_3mf, mesh_obj, mesh_stl, read_stored_zip,
};
use meshcheck::{check_3mf, check_stl};

/// An octahedron of radius 2 around (1, 1, 1).
fn octa() -> Mesh {
    let v =
        vec![[3.0, 1.0, 1.0], [-1.0, 1.0, 1.0], [1.0, 3.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 3.0], [1.0, 1.0, -1.0]];
    let t = vec![[0, 2, 4], [2, 1, 4], [1, 3, 4], [3, 0, 4], [2, 0, 5], [1, 2, 5], [3, 1, 5], [0, 3, 5]];
    Mesh::new(v, t)
}

#[test]
fn octahedron_is_a_closed_outward_solid() {
    let m = octa();
    let r = manifold_check(&m);
    assert!(r.ok, "{r:?}");
    assert_eq!(r.shells, 1);
    // Volume of an octahedron of radius a: 4a³/3.
    assert!((m.volume_mm3 - 32.0 / 3.0).abs() < 1e-9);
    assert_eq!(m.bbox, [[-1.0, -1.0, -1.0], [3.0, 3.0, 3.0]]);
}

#[test]
fn three_mf_parses_back_with_millimetres_metadata_and_the_document() {
    let m = octa();
    let meta = MeshMeta {
        title: "octa & co".into(),
        designer: Some("Ingrid".into()),
        description: Some("test".into()),
        creation_date: Some("2026-10-26".into()),
        application: None,
        vendor: vec![("purpose".into(), "solid".into())],
    };
    let doc = EmbeddingPayload { bytes: br#"{"format":"knot"}"#.to_vec(), mime: "application/json".into() };
    let bytes = mesh_3mf(&m, &meta, Some(&doc)).unwrap();
    assert_eq!(&bytes[..4], b"PK\x03\x04");
    let parts = read_stored_zip(&bytes).expect("stored zip");
    let names: Vec<&str> = parts.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["[Content_Types].xml", "_rels/.rels", "3D/3dmodel.model", EMBED_PART]);
    let text = |i: usize| String::from_utf8(parts[i].1.clone()).unwrap();
    let types_text = text(0);
    let types = roxmltree::Document::parse(&types_text).unwrap();
    assert!(types.descendants().any(|n| n.attribute("Extension") == Some("model")));
    assert!(types.descendants().any(|n| n.attribute("PartName") == Some("/Metadata/knot.json")));
    let rels_text = text(1);
    let rels = roxmltree::Document::parse(&rels_text).unwrap();
    let targets: Vec<(&str, &str)> = rels
        .descendants()
        .filter(|n| n.has_tag_name("Relationship"))
        .map(|n| (n.attribute("Target").unwrap(), n.attribute("Type").unwrap()))
        .collect();
    assert_eq!(targets[0], ("/3D/3dmodel.model", "http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"));
    assert_eq!(
        targets[1],
        ("/Metadata/knot.json", "http://schemas.openxmlformats.org/package/2006/relationships/mustpreserve")
    );
    assert_eq!(parts[3].1, doc.bytes);
    let model_text = text(2);
    let model = roxmltree::Document::parse(&model_text).unwrap();
    let root = model.root_element();
    assert_eq!(root.attribute("unit"), Some("millimeter"));
    let md = |name: &str| {
        model
            .descendants()
            .find(|n| n.has_tag_name("metadata") && n.attribute("name") == Some(name))
            .and_then(|n| n.text())
    };
    assert_eq!(md("Title"), Some("octa & co"));
    assert_eq!(md("Designer"), Some("Ingrid"));
    assert_eq!(md("CreationDate"), Some("2026-10-26"));
    assert_eq!(md("Application"), Some(concat!("Knotwork ", env!("CARGO_PKG_VERSION"))));
    assert_eq!(md("knot:purpose"), Some("solid"));
    let c = check_3mf(&bytes);
    assert_eq!((c.vertices, c.triangles), (6, 8));
    assert!(c.closed && c.oriented && c.volume > 0.0, "{c:?}");
    // Deterministic, and without the payload there is no fourth part.
    assert_eq!(bytes, mesh_3mf(&m, &meta, Some(&doc)).unwrap());
    let bare = mesh_3mf(&m, &meta, None).unwrap();
    assert_eq!(read_stored_zip(&bare).unwrap().len(), 3);
}

#[test]
fn binary_stl_has_counts_and_outward_normals() {
    let m = octa();
    let bytes = mesh_stl(&m);
    assert_eq!(bytes.len(), 84 + 50 * 8);
    assert!(String::from_utf8_lossy(&bytes[..80]).contains("units mm"));
    let c = check_stl(&bytes);
    assert_eq!(c.triangles, 8);
    assert_eq!(c.vertices, 6);
    assert!(c.closed && c.oriented && c.normals_agree, "{c:?}");
    assert!((c.volume - 32.0 / 3.0).abs() < 1e-4);
}

#[test]
fn obj_lists_vertices_and_one_based_faces() {
    let m = octa();
    let text = String::from_utf8(mesh_obj(&m, "octa ring")).unwrap();
    assert!(text.contains("# units mm\n"));
    assert!(text.contains("o octa_ring\n"));
    assert_eq!(text.lines().filter(|l| l.starts_with("v ")).count(), 6);
    assert_eq!(text.lines().filter(|l| l.starts_with("f ")).count(), 8);
    assert!(text.contains("v 3 1 1\n"));
    assert!(text.contains("f 1 3 5\n"));
}
