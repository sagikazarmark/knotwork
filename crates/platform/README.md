# knotwork-platform

Platform shims for [Knotwork](https://github.com/sagikazarmark/knotwork): the editor
talks to small capability traits — `DocumentStore`, `Clipboard`, `Printer`,
`Share`, `Prefs`, `Clock` — and adapts its UI to the `Capabilities` the
`Platform` reports, so the app holds no `cfg(target_arch)` branches.
Specification: [`docs/spec/06-platform-cli.md`](../../docs/spec/06-platform-cli.md).

| module | target | backing |
|---|---|---|
| `native` | Windows, macOS, Linux | `rfd` dialogs (XDG portal on Linux, no GTK), atomic temp-file + rename writes, `recovery/` slots and `recent.json` in the data dir, `prefs.json` in the config dir, `arboard`, PDFs opened with `open` |
| `web` | `wasm32` | File System Access when present (per call), `<a download>` otherwise; IndexedDB `knot` v1 (`autosave`, `recent`); `localStorage`; Clipboard API; hidden-iframe printing; Web Share with copy fallback |
| `memory` | all | in-memory fakes with scripted dialogs |

```rust
use knotwork_platform::{Platform, SaveOutcome};

async fn save(platform: &Platform, bytes: &[u8]) -> knotwork_platform::Result<()> {
    match platform.store.save_as("plait-5x7.knot", bytes).await? {
        SaveOutcome::InPlace(handle) => println!("saved {}", handle.name()),
        SaveOutcome::Downloaded { name } => println!("{name} — downloaded copy"),
        SaveOutcome::Cancelled => {}
    }
    Ok(())
}
```

`contract::run_document_store`, `run_prefs` and `run_clipboard` are the
conformance suites every implementation passes; `qr_svg` renders share links
as QR codes; `classify` tells a `.knot` Document, an SVG/PNG with an embedded
Document and an underlay image apart.

Nothing in this crate touches the network.

## License

MIT OR Apache-2.0
