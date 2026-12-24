//! SSR checks of the Packs page parts: the installed list with an
//! imported pack (source, counts, licence, seal, switch, export, remove,
//! shadowing), the validation report shown before installing, and the
//! "Save my work as a pack" form.

use std::path::Path;
use std::rc::Rc;

use dioxus::prelude::*;
use knotwork_format::pack::archive;
use knotwork_studio::core::packs::{PackSet, USER_PACKS_PREF, preview_knotpack};
use knotwork_studio::core::state::Session;
use knotwork_studio::ui::ctl::Ctl;

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn render(root: fn() -> Element) -> String {
    let _guard = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    knotwork_studio::i18n::set_lang(knotwork_studio::i18n::Lang::En);
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// The example community pack folder's files.
fn example_files() -> Vec<(String, Vec<u8>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/examples/acme-corners");
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.file_name().unwrap().to_string_lossy().starts_with('.') {
                continue;
            }
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                out.push((rel, std::fs::read(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(&root, &root, &mut out);
    out
}

/// The example pack built as `knotwork pack build` builds it.
fn example_knotpack() -> Vec<u8> {
    archive::build(&example_files()).unwrap().bytes
}

#[component]
fn ManagerRoot() -> Element {
    let platform = use_context_provider(|| {
        let p = knotwork_platform::Platform::memory();
        let set = PackSet::bundled();
        let u = knotwork_studio::core::packs::import_knotpack(&example_knotpack(), &set).unwrap();
        p.prefs.set(USER_PACKS_PREF, &set.with_user(u).stored_value()).unwrap();
        p
    });
    use_context_provider(|| Ctl::new(Session::default()));
    use_context_provider(|| knotwork_studio::ui::packs::PacksCtl::load(platform.clone()));
    rsx! {
        knotwork_studio::ui::lifecycle::DocHost { knotwork_studio::ui::pack_manager::PackManager {} }
    }
}

#[test]
fn the_manager_lists_an_imported_pack_with_its_controls() {
    let html = render(ManagerRoot);
    let row = html.split("data-pack=\"acme.corners\"").nth(1).expect("the imported pack is listed");
    let row = row.split("</li>").next().unwrap();
    assert!(row.contains("Acme corners 1.0.0"), "{row}");
    assert!(row.contains(">Imported<"));
    assert!(row.contains("2 Templates, 0 lessons, 0 exercises, 0 corpus entries, 1 preset"), "{row}");
    assert!(row.contains("Licence: CC0-1.0"));
    assert!(row.contains("data-integrity=\"verified\"") && row.contains("Sealed: the files are intact."));
    assert!(row.contains("data-enable=\"acme.corners\"") && row.contains("checked"));
    assert!(row.contains("data-export=\"acme.corners\"") && row.contains("data-remove=\"acme.corners\""));
    assert!(!row.contains("Replaces"), "the example shadows nothing");
    // The bundled pack first.
    assert!(html.find("data-pack=\"knot.default\"").unwrap() < html.find("data-pack=\"acme.corners\"").unwrap());
}

#[component]
fn PreviewRoot() -> Element {
    let platform = use_context_provider(knotwork_platform::Platform::memory);
    use_context_provider(|| Ctl::new(Session::default()));
    use_context_provider(|| knotwork_studio::ui::packs::PacksCtl::load(platform.clone()));
    // A pack that takes a bundled Template id and has no licence.
    let mut files = example_files();
    let m = files.iter_mut().find(|(p, _)| p == "pack.json").unwrap();
    let mut v: serde_json::Value = serde_json::from_slice(&m.1).unwrap();
    v.as_object_mut().unwrap().remove("licence");
    v["templates"][0]["id"] = "knot.plait.5x7".into();
    m.1 = v.to_string().into_bytes();
    let bytes = archive::build(&files).unwrap().bytes;
    let preview = preview_knotpack(&bytes, &PackSet::bundled()).unwrap();
    let pending = use_signal(|| Some(Rc::new(preview)));
    rsx! {
        knotwork_studio::ui::lifecycle::DocHost { knotwork_studio::ui::pack_manager::PreviewReport { pending } }
    }
}

#[test]
fn the_report_before_installing_shows_seal_issues_and_shadows() {
    let html = render(PreviewRoot);
    assert!(html.contains("Check “Acme corners” before installing"), "{html}");
    assert!(html.contains("acme.corners 1.0.0 · Licence: no licence"));
    assert!(html.contains("data-integrity=\"verified\""));
    assert!(html.contains("licence-missing") && html.contains("id-reserved"), "{html}");
    assert!(html.contains("It replaces one item already loaded:"));
    assert!(html.contains("knot.plait.5x7 → knot.default"));
    let install = html.split("id=\"packs-install\"").nth(1).unwrap().split('>').next().unwrap();
    assert!(!install.contains("disabled"), "warnings do not block: {install}");
}

#[component]
fn DamagedRoot() -> Element {
    let platform = use_context_provider(knotwork_platform::Platform::memory);
    use_context_provider(|| Ctl::new(Session::default()));
    use_context_provider(|| knotwork_studio::ui::packs::PacksCtl::load(platform.clone()));
    let mut files = archive::open(&example_knotpack()).unwrap().files;
    files.iter_mut().find(|(p, _)| p == "README.md").unwrap().1.extend_from_slice(b"edited\n");
    let bytes = archive::write(&files, archive::Method::Deflate).unwrap();
    let preview = preview_knotpack(&bytes, &PackSet::bundled()).unwrap();
    let pending = use_signal(|| Some(Rc::new(preview)));
    rsx! {
        knotwork_studio::ui::lifecycle::DocHost { knotwork_studio::ui::pack_manager::PreviewReport { pending } }
    }
}

#[test]
fn a_pack_edited_after_its_build_cannot_be_installed() {
    let html = render(DamagedRoot);
    assert!(html.contains("data-integrity=\"mismatch\""));
    assert!(html.contains("The files changed after the pack was built."));
    let install = html.split("id=\"packs-install\"").nth(1).unwrap().split('>').next().unwrap();
    assert!(install.contains("disabled"), "{install}");
}

#[component]
fn MakeRoot() -> Element {
    let platform = use_context_provider(knotwork_platform::Platform::memory);
    let mut s = Session::default();
    s.doc.document.meta.title = Some("Mine".into());
    use_context_provider(|| Ctl::new(s));
    use_context_provider(|| knotwork_studio::ui::packs::PacksCtl::load(platform.clone()));
    rsx! {
        knotwork_studio::ui::lifecycle::DocHost { knotwork_studio::ui::pack_manager::MakePackForm {} }
    }
}

#[test]
fn the_save_as_pack_form_offers_the_users_content() {
    let html = render(MakeRoot);
    assert!(html.contains("Save my work as a pack"));
    for id in ["pack-make-id", "pack-make-name", "pack-make-licence", "pack-make-save"] {
        assert!(html.contains(&format!("id=\"{id}\"")), "{id}");
    }
    assert!(html.contains("value=\"CC0-1.0\"") && html.contains("value=\"my.knots\""));
    assert!(html.contains("The open Design as a Template<") || html.contains("The open Design as a Template"));
    assert!(html.contains("My calibrated Materials (none yet)"));
}

#[component]
fn StyleRoot() -> Element {
    let platform = use_context_provider(|| {
        let p = knotwork_platform::Platform::memory();
        let set = PackSet::bundled();
        let u = knotwork_studio::core::packs::import_knotpack(&example_knotpack(), &set).unwrap();
        p.prefs.set(USER_PACKS_PREF, &set.with_user(u).stored_value()).unwrap();
        p
    });
    use_context_provider(|| Ctl::new(Session::default()));
    use_context_provider(|| knotwork_studio::ui::packs::PacksCtl::load(platform.clone()));
    rsx! { knotwork_studio::ui::style_panel::StyleContents {} }
}

#[test]
fn a_packs_style_preset_is_offered_in_the_style_panel() {
    let html = render(StyleRoot);
    assert!(html.contains("value=\"acme.corners.leather\""), "the pack's Style preset is listed");
    assert!(html.contains(">Leather tooling<"));
    assert!(html.contains("value=\"knot.bold\""), "after the bundled ones");
}
