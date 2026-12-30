# 06 — Platform shims and CLI

Status: v1.0 of the detailed specification for `knotwork-platform` and `knotwork-cli`. Terms are from `CONTEXT.md`; requirement IDs are from `docs/archive/requirements/brief.md`; crate rules are from `00-architecture.md`. Covers FR-92, FR-93, FR-100, FR-101 (CLI surface), FR-102 (CLI determinism), FR-103 (C); TR-06, TR-13, TR-32; NFR-01, NFR-03, NFR-08; UC-08, UC-09, UC-10, UC-20; decisions D3, D9, D17.

## 1. Problem statement

The editor must be the same program in a browser tab and in a native window (D3), yet the two environments differ in exactly the places a user notices: where a file goes when they press Save, whether "Save" exists at all, how a PDF reaches a printer, what the clipboard accepts, and whether the program works when the Wi-Fi drops. The Dioxus app must never contain `cfg(target_arch)` branches for these; it talks to capability traits and adapts its UI to what the platform reports (hide "Save" when only "Download" exists). Firefox and Safari have no save-as picker; Chromium does; desktop has real paths. Autosave must be a safety net that never becomes the primary store (FR-92; the wood carver's objection), and nothing may leave the device without an explicit action (FR-93, ADR 0007).

Separately, the maker and developer personas want everything the GUI can do to be scriptable: a laser seller renders a coaster with a profile, size and kerf in one command (UC-08); checks a lattice against a material and gets a JSON report and an exit code (UC-09); runs a size series in one invocation (UC-10); a developer generates seeded designs that hash identically on Linux, macOS and wasm32 (UC-20) and pipes stdin to stdout. The CLI must be a thin wrapper: if it can do something, a crate can do it (principle 7).

## 2. Solution

`knotwork-platform` defines seven small traits — `DocumentStore`, `Clipboard`, `Printer`, `Share`, `Prefs`, `Clock`, and a `Capabilities` value reported by the aggregate `Platform` — and ships two implementations selected by `cfg(target_arch = "wasm32")`, plus an in-memory fake for tests. All methods are `async` and non-`Send` (the browser is single-threaded; Dioxus desktop drives futures on the main thread). The web implementation feature-detects the File System Access API per call and falls back to `<a download>`; autosaves to IndexedDB; uses the Clipboard API, `window.print` on a PDF blob, and the Web Share API. The native implementation uses `rfd` dialogs, atomic `std::fs` writes, `arboard`, and opens PDFs with the system viewer. A service worker gives the web build offline operation after first load.

`knotwork-cli` builds the `knotwork` binary with `clap`: `render`, `convert`, `random`, `analyze`, `check`, `schema`, `batch`, `watch`, `presets`, `import`, `compact`. It parses arguments, moves bytes, and calls `knotwork-format` → `knotwork-core` → `knotwork-geom` → `knotwork-fab`/`knotwork-render`; it owns no algorithm. Sizes, seeds, Profiles, Materials and Purposes are passed through; exit codes and JSON envelopes are fixed here.

## 3. User stories

### A — Platform

- **A1 Double-click opens (desktop).** As Tamás, I double-click `lid.knot` in Explorer and the app opens it. AC: `.knot` is associated with the app by the bundle; the path arrives as a launch argument; the Document is loaded before the first frame.
- **A2 Drag-drop opens (web).** As Anne on a Chromebook, I drag a `.knot` (or an exported SVG/PNG with an embedded Document) onto the tab and it opens. AC: no upload; dropped bytes are read in-page; an SVG without embedded Document is offered as an underlay instead.
- **A3 Save in place where possible.** As Marcus on Chrome, I press Save and the file I opened is overwritten. AC: `Capabilities.save_in_place == true`; `SaveOutcome::InPlace`; title loses the modified marker.
- **A4 Download with the same name otherwise.** As Anne on Firefox, I press Save and `plait-5x7.knot` lands in Downloads. AC: `SaveOutcome::Downloaded { name }`; the title shows "(downloaded copy)"; the UI explains where the file went.
- **A5 Save As.** As Tamás, I choose Save As and get a native dialog pre-filled with the current name and `.knot` filter. AC: `rfd` save dialog; the new path becomes the Handle; the recent list is updated.
- **A6 Autosave to a recovery slot.** As Anne mid-lesson, the tab crashes; on reopening, the app offers "Recover unsaved work on 'plait-5x7' from 10:42?". AC: autosave every 30 s while modified; slot keyed by Document id; Recover / Discard / Keep; nothing leaves the device.
- **A7 Autosave is not the store.** As Tamás, I never see a design that exists only in browser storage without a clear "Download your file" affordance. AC: the modified-unsaved state shows a persistent save prompt after the first autosave on web.
- **A8 Recent files.** As Tamás, the Document menu lists my last 20 Documents by name and folder. AC: desktop stores paths in the prefs dir; web stores names (and handles on Chromium); entries whose file is gone are shown greyed; "Clear recent" exists.
- **A9 Never upload.** As Ingrid, loading or saving a Document causes no network request. AC: a Playwright test asserts zero requests after load during open/save/export; there is no server in the core build.
- **A10 Import an underlay.** As a tattoo designer, I import a PNG sketch or SVG outline as a reference underlay. AC: `import_file` with an image filter returns bytes + MIME; the app positions it in mm.
- **A11 Export with a sensible filename.** As Marcus, exporting a laser SVG proposes `coaster_lightburn_89mm.svg`. AC: `export(name, mime, bytes)` uses the filename template defaults; desktop opens a save dialog; Chromium a save picker; Firefox/Safari download.
- **A12 Copy SVG to the clipboard.** As Priya, I press Copy and paste into Inkscape or Affinity Designer and get vector objects. AC: `image/svg+xml` and `text/plain` are both written where the browser allows; on desktop the SVG text is written; both targets paste as paths.
- **A13 Copy PNG.** As Anne, I copy a PNG of the knot and paste into Google Slides. AC: `image/png` ClipboardItem on web; `arboard` image on desktop.
- **A14 Print a PDF at 100 %.** As Tamás, Print produces the true-scale PDF and hands it to the OS. AC: desktop opens the PDF in the system viewer; web shows the browser print dialog over the PDF; the UI says "Print at 100 % / Actual size — do not fit to page" and the PDF carries the 100 mm scale bar (from `knotwork-fab`).
- **A15 Download-then-teacher-prints.** As Anne, pupils cannot print, so I need "Download PDF" as a first-class button. AC: export PDF works on Firefox/Safari/Chromium without FS Access.
- **A16 Share a link and show a QR.** As Anne, I share a Compact code URL and project a QR code. AC: URL carries the code in the fragment (never sent to a server); Web Share sheet where available, otherwise copied; QR rendered in-app.
- **A17 Offline after first load.** As Anne, the Wi-Fi drops and the app keeps working, including reload. AC: service worker precaches all hashed assets; no third-party origins; works in a plain tab without PWA install.
- **A18 Capability-driven UI.** As any user, I never see a Save button that silently downloads. AC: the app reads `Capabilities` once at start and per-call outcomes; Firefox shows "Download" where Chromium shows "Save".
- **A19 Prefs survive restart.** As Ingrid, my unit choice (mm, decimal comma) and last Material persist. AC: `Prefs` is a small string key–value store (localStorage / `prefs.json`).
- **A20 Atomic desktop writes.** As Tamás, a power cut during save never leaves a truncated `.knot`. AC: temp file + fsync + rename in the same directory.

### B — CLI

- **B1 Render with profile, size and kerf.** `knotwork render coaster.knot --profile lightburn --size 89mm --kerf 0.15 -o coaster.svg`. AC: opens in LightBurn with three layers in mm; exit 0; report on stderr.
- **B2 Check with a material.** `knotwork check lattice.knot --purpose laser --material ply_3 --json`. AC: JSON report with pieces, islands, min bridge, offered fixes; exit 2 on errors, 0 when clean.
- **B3 Force through.** `knotwork render … --force` writes the Artifact despite validation errors. AC: exit 0, `forced: true` in the report, errors still listed.
- **B4 Batch sizes with constant gap.** `knotwork batch coaster.knot --sizes 3in,3.5in,4in --keep gap --profile lightburn --out-dir out/`. AC: three validated SVGs; gap 2.0 ± 0.05 mm in each; one summary report.
- **B5 Ring size run.** `knotwork batch ring.knot --ring ISO:50-66:2 --format 3mf --name "{design}_{system}{ring}.{ext}"`. AC: nine files; strand count per size in the report; inner diameter from the ISO table.
- **B6 Seeded random, identical everywhere.** `knotwork random --seed 42 --grid 12x8 --density 0.3 --single-strand -o -`. AC: identical sha256 on Linux, macOS, Windows and wasm32; seed echoed on stderr; a different seed yields a different Design.
- **B7 Schema.** `knotwork schema document > knot.schema.json`. AC: valid JSON Schema (draft 2020-12) generated from the format DTOs; `report`, `preset`, `compact` variants exist.
- **B8 Convert.** `knotwork convert old.knot new.knot` migrates to the current `format_version`; `knotwork convert out.svg back.knot` extracts the embedded Document. AC: `save(load(x))` canonical-equal; exit 3 if nothing embedded.
- **B9 Watch.** `knotwork watch d.knot --view skeleton -o d.svg` re-renders on every save. AC: debounce 200 ms; errors printed without exiting; `--json` emits one NDJSON event per run.
- **B10 Stdin/stdout.** `knotwork random … -o - | knotwork render - --format png -o - > out.png`. AC: `-` works for every input and output; binary output is never written to a TTY without `--force-tty`.
- **B11 Plotter centrelines.** `knotwork render d.knot --view skeleton --order strand --under-gap none -o d.svg`. AC: path count == strand count; `vpype linemerge` is a no-op; mm units.
- **B12 Tile PNG.** `knotwork render torus.knot --tile --format png --size 512px -o t.png`. AC: opposite edge pixel rows identical; period printed in mm on stderr and in the report.
- **B13 Analyze.** `knotwork analyze d.knot --json`. AC: strands, crossings, regions, Validity, gcd prediction and match, per-strand lengths.
- **B14 Presets.** `knotwork presets list --kind material` and `knotwork presets show pet_190`. AC: built-in and user Presets listed with source and "tested by".
- **B15 Import a celtic-knot-maker URL.** `knotwork import --from ckm-url 'https://…?…' -o d.knot`. AC: a Document with the same Grid and Breaks; exit 3 on an unparseable URL.
- **B16 Compact code.** `knotwork compact encode d.knot --url` prints a shareable URL; `knotwork compact decode K1… -o d.knot` rebuilds the Grid Design. AC: round-trip for Grid Designs; non-Grid input exits 2 with a clear message.
- **B17 Exit codes are stable.** AC: 0 ok, 1 usage, 2 validation, 3 I/O, 4 internal; documented in `--help` and tested.
- **B18 Help is complete.** `knotwork <cmd> --help` lists every flag with its default. AC: snapshot-tested.

## 4. Domain model

### 4.1 Platform traits

```rust
// All trait methods are async and !Send. `BoxFuture<'a, T>` is Pin<Box<dyn Future<Output = T> + 'a>>.
// Written with #[async_trait(?Send)] so the app can hold Rc<dyn Trait>.

pub struct Handle(Rc<HandleInner>);            // opaque; Clone; Debug prints name only
impl Handle {
    fn name(&self) -> &str;                     // "coaster.knot"
    fn location_hint(&self) -> Option<String>;  // "~/Designs" on native; None on web
    fn can_save_in_place(&self) -> bool;        // native path, or web FileSystemFileHandle
}

pub struct Opened { bytes: Vec<u8>, handle: Option<Handle>, name: String, mime: Option<String> }

pub enum OpenHint {
    Dialog { filter: FileFilter },              // show the picker
    Launch(LaunchFile),                         // OS file association / PWA launchQueue
    Dropped(DroppedFile),                       // from a drag-drop event (platform-specific inner)
    Recent(RecentEntry),
}

pub struct FileFilter { label: &'static str, extensions: &'static [&'static str], mimes: &'static [&'static str] }
pub const KNOT_FILTER: FileFilter;              // ["knot"], ["application/vnd.knot+json"]
pub const UNDERLAY_FILTER: FileFilter;          // ["svg","png","jpg","jpeg"], image/*

pub enum SaveOutcome { InPlace(Handle), Downloaded { name: String }, Cancelled }
pub enum ExportOutcome { Saved(Handle), Downloaded { name: String }, Cancelled }

pub struct SlotId(pub Uuid);                    // = Document id
pub struct Recovered { bytes: Vec<u8>, saved_at: Option<Timestamp>, origin_name: String, origin: Option<Handle> }
pub struct SlotInfo { slot: SlotId, origin_name: String, saved_at: Option<Timestamp>, size: usize }

pub struct RecentEntry { name: String, handle: Option<Handle>, last_opened: Option<Timestamp>, location_hint: Option<String> }

#[async_trait(?Send)]
pub trait DocumentStore {
    async fn open(&self, hint: OpenHint) -> Result<Option<Opened>>;          // None = cancelled
    async fn save(&self, handle: &Handle, bytes: &[u8]) -> Result<SaveOutcome>;
    async fn save_as(&self, suggested: &str, bytes: &[u8]) -> Result<SaveOutcome>;
    async fn autosave(&self, slot: SlotId, bytes: &[u8], origin: Option<&Handle>, name: &str) -> Result<()>;
    async fn recover(&self, slot: SlotId) -> Result<Option<Recovered>>;
    async fn list_recoverable(&self) -> Result<Vec<SlotInfo>>;
    async fn clear_slot(&self, slot: SlotId) -> Result<()>;
    async fn recent(&self) -> Result<Vec<RecentEntry>>;
    async fn forget_recent(&self, entry: Option<&RecentEntry>) -> Result<()>; // None = clear all
    async fn import_file(&self, filter: &FileFilter) -> Result<Option<Opened>>;
    async fn export(&self, suggested: &str, mime: &str, bytes: &[u8]) -> Result<ExportOutcome>;
}

#[async_trait(?Send)]
pub trait Clipboard {
    async fn write_text(&self, text: &str) -> Result<()>;
    async fn write_svg(&self, svg: &str) -> Result<()>;      // image/svg+xml + text/plain where possible
    async fn write_png(&self, png: &[u8]) -> Result<()>;
    async fn read_text(&self) -> Result<Option<String>>;
}

#[async_trait(?Send)]
pub trait Printer {
    async fn print_pdf(&self, pdf: &[u8], title: &str) -> Result<PrintOutcome>;   // Dialog | OpenedViewer | Unsupported
    async fn print_current_page(&self) -> Result<PrintOutcome>;                   // window.print(); Unsupported natively
}

pub enum ShareOutcome { Shared, Copied, Unsupported }
#[async_trait(?Send)]
pub trait Share {
    fn url(&self, code: &str) -> String;                                  // base + "#k=" + code
    async fn share(&self, title: &str, text: &str, url: &str) -> Result<ShareOutcome>;
}
pub fn qr_svg(url: &str) -> Result<String>;     // M1-02 as shipped: drawn here with the `qrcode` crate (EC level M, 4-module quiet zone, 8 px/module intrinsic size); `Unsupported` when the text exceeds a version-40 symbol; both targets
// qr_png: not implemented as of M2 (no caller needs it yet)

pub trait Prefs {                                 // sync: localStorage / small JSON file
    fn get(&self, key: &str) -> Option<String>;
    fn set(&self, key: &str, value: &str) -> Result<()>;
    fn remove(&self, key: &str) -> Result<()>;
}
pub trait Clock { fn now(&self) -> Option<Timestamp>; fn locale(&self) -> String; }  // Option: tests may have no clock

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Capabilities {
    pub save_in_place: bool, pub save_as_dialog: bool, pub open_dialog: bool,
    pub autosave: bool, pub recent_handles: bool,
    pub clipboard_text: bool, pub clipboard_svg: bool, pub clipboard_png: bool, pub clipboard_read: bool,
    pub print_pdf_inline: bool, pub print_page: bool,
    pub share_sheet: bool, pub offline: bool, pub file_association: bool, pub drag_drop: bool,
}

pub struct Platform {
    pub store: Rc<dyn DocumentStore>, pub clipboard: Rc<dyn Clipboard>, pub printer: Rc<dyn Printer>,
    pub share: Rc<dyn Share>, pub prefs: Rc<dyn Prefs>, pub clock: Rc<dyn Clock>, pub caps: Capabilities,
}
impl Platform { pub fn detect() -> Platform; pub fn memory() -> Platform; }

pub enum Error { Cancelled, PermissionDenied, NotFound(String), Unsupported(&'static str), Io(String), Quota, Internal(String) }
```

`Timestamp` is a `u64` of Unix milliseconds. A Compact code is a plain `String` produced by `knotwork_format::compact::encode` (05 §5; there is no `CompactCode` newtype).

### 4.2 CLI model

```rust
#[derive(Parser)] #[command(name = "knot", version, about)]
struct Cli { #[command(flatten)] global: Global, #[command(subcommand)] cmd: Command }

struct Global { json: bool, quiet: bool, verbose: u8, color: ColorChoice, presets_dir: Option<PathBuf> }

enum Command { Render(RenderArgs), Convert(ConvertArgs), Random(RandomArgs), Analyze(AnalyzeArgs), Check(CheckArgs),
               Schema(SchemaArgs), Batch(BatchArgs), Watch(WatchArgs), Presets(PresetsCmd), Import(ImportArgs), Compact(CompactCmd) }

#[repr(u8)] enum Exit { Ok = 0, Usage = 1, Validation = 2, Io = 3, Internal = 4 }

enum Input  { Stdin, Path(PathBuf), Compact(String) }        // "-" | path | "compact:<code>"
enum Output { Stdout, Path(PathBuf), Dir(PathBuf) }                // "-" | path | directory (batch)
struct OutputSpec { out: Output, format: Format }                 // format from --format, else extension, else svg

enum Format { Knot, Svg, Png, Pdf, Dxf, Stl, ThreeMf, Glb, Tex, Json }

struct JsonEnvelope<T> { schema: &'static str, tool: ToolInfo, ok: bool, exit: u8, forced: bool, body: T }
struct ToolInfo { name: &'static str, version: &'static str, core: &'static str, prng: &'static str /* "chacha8" */ }
struct JsonError { code: &'static str, message: String, details: serde_json::Value }

// Report bodies: AnalyzeBody and CheckBody wrap knotwork-core counts and the knotwork-fab Validation report (see §6.12).
```

Filename template grammar (expansion lives in `knotwork_fab::batch::FilenameTemplate` so the GUI reuses it):

```
template := ( literal | "{" token [":" width] "}" )*
token    := design | profile | purpose | material | view | format | ext | size | w | h | cell
          | system | ring | seed | index | strands | date
width    := digits                       // zero-padded integers: {index:03}
```

`{design}` is the Document title or the input file stem; `{size}` echoes the requested size as typed (`89mm`, `3.5in`); `{w}`/`{h}` are mm with one decimal; `{system}`/`{ring}` are the ring-size system and value; `{date}` is `YYYYMMDD`. Unknown tokens are a usage error. Expanded names are sanitised (`/ \ : * ? " < > |` → `-`). Defaults: `{design}.{ext}` for single renders; `{design}_{size}.{ext}` for `--sizes`; `{design}_{system}{ring}.{ext}` for `--ring`; `{design}_{profile}_{size}.{ext}` when a Profile is given.

## 5. Interfaces

### 5.1 CLI grammar

Global flags accepted before or after the subcommand: `--json`, `-q/--quiet`, `-v/--verbose` (repeatable), `--color auto|always|never`, `--presets-dir <dir>` (also `KNOTWORK_PRESETS`), `--help`, `--version` (prints crate versions and the PRNG name).

```
knotwork render <in|-|compact:CODE> [-o <out|->] [--format svg|png|pdf|dxf|stl|3mf|glb|tex]
     [--purpose screen|print|transfer|stencil|laser|plotter|cnc|solid|chart]
     [--profile <id>] [--material <id>] [--style <preset-id|file.json>]
     [--view finished|skeleton|construction|xray|stencil]          (default finished)
     [--size <L[unit]|WxH[unit]> | --cell <mm>]  [--keep gap|width|cells]
     [--kerf <mm>] [--under-gap none|break|<mm>] [--order strand|layer|inner-first]
     [--layers cut,score,engrave,registration] [--engrave regions|regions-a|regions-b|ribbons|none]
     [--score centrelines|edges|none] [--pen-width <mm>] [--tool <id|file.tool.json>]
     [--frame-margin <mm>] [--pencil-offset <mm>] [--repeat <mm>]
     [--registration crosshair|tick|none] [--two-layer] [--mat-tiles]
     [--flatten <mm>] [--dpi N] [--tile] [--weave-height <mm>]
     [--paper A4|A3|Letter|Legal|Tabloid|WxHmm] [--margin <mm>] [--mirror] [--no-scale-bar]
     [--set <path>=<value>]...
     [--embed|--no-embed] [--strict] [--force] [--report <path|->] [--force-tty]

knotwork check  <in|-> [--purpose P] [--profile ID] [--material ID] [--style ID|FILE] [--size … | --cell mm] [--kerf mm]
     [--frame-margin mm] [--pencil-offset mm] [--stencil] [--tool ID|FILE] [--json] [--strict] [--force] [--report <path>]
     [--fix -o <out.knot>]
knotwork random --seed <u64> --grid <CxR> [--density 0.30] [--symmetry none|h|v|hv|rot2|rot4]
     [--single-strand] [--mask <shape.svg>] [--border open|closed] [--filter tails,ladders,donuts]
     [--tries 1000] [--print-seed] [-o <out|->]
knotwork analyze <in|-> [--json] [--strands] [--regions] [--pd-code] [--what-if <col,row>]
knotwork fit     [<in>] --length <len> [--unit <len>] [--cells N] [--corners N --corner-cells N]
     [--policy stretch|spacer|exact] [--tolerance 5] [--exclude <len>]... [--json]          # M3-04, 04 §6.8
knotwork convert <in|-> <out|-> [--format knot|json|tex] [--format-version N] [--pretty|--compact] [--strip view,style]
knotwork batch   <in>... (--sizes <list> | --ring <SYS:FROM-TO[:STEP]>) [--keep gap|width|cells]
     [--profiles a,b] [--formats svg,dxf] --out-dir <dir> [--name <template>] [--jobs N] [--json] [--force] [--strict]
knotwork watch   <in> [render flags...] [--once] [--clear]
knotwork schema  [document|report|preset|compact] [-o <out|->] [--list]
knotwork presets list [--kind profile|material|purpose|style|paper] [--json]
knotwork presets show <id> [--json]
knotwork import  --from ckm-url|ascii|compact|knot|tikz|font|knotter [--keymap knots-zoo|clanbadge] <in|-|URL> -o <out|->
knotwork compact encode <in|-> [--url [--base URL]] [--qr svg|png -o <file>]
knotwork compact decode <code|-> -o <out|->
```

Defaults and rules:

- **Format** comes from `--format`, else the output extension, else `svg`; stdout with no `--format` is `svg` for `render` and `knot` for `random`/`convert`/`import`/`decode`.
- **Purpose/Profile.** A Profile implies its Purpose, using 04 §4's bundled ids verbatim: `lightburn | glowforge | xtool | generic_laser` → Laser; `cricut_12x12 | cricut_12x24 | cricut_knife | silhouette_svg | silhouette_dxf | generic_plotter` → Cut stencil (or Plotter when `--purpose plotter`); `carbide_create | vcarve | easel | generic_cnc` → CNC; `generic_svg | generic_dxf2000` → taken from `--purpose`. `--purpose` with a conflicting Profile is a usage error. Without either: `screen` for svg/png, `print` for pdf, Laser + `generic_dxf2000` for dxf, `solid` for stl/3mf/obj/blender (glb is not implemented); `tex` (TikZ) is a Document-level export and belongs to `convert`, so `render --format tex` is a usage error.
- **`--size`** is always a *physical* size and always carries a unit: `89mm` fits the Design's longest side (Scaffold bounding box, excluding margins) to 89 mm; `89x60mm` fits inside the box preserving aspect; `512px` is pixels at `--dpi` (default 300) for png only; a Polar Source interprets a single length as the outer diameter. `--cell <mm>` sets cell pitch instead and is exclusive with `--size`. **Cell counts never go through `--size`**: `random` and `convert --resize` take `--grid <CxR>`. A unitless `--size` is a usage error (exit 1) so Marcus's `--size 89mm` and Priya's `--grid 12x8` can never be confused (persona review 2026-10-24). Default: the Document's own size.
- **`--keep`.** Rewrites Style units before scaling: `gap` fixes the Gap in mm at the base size (ribbon scales — Marcus); `width` fixes the Width in mm; `cells` keeps the cell counts and the Document's ratios (04 `Keep::{Gap, Width, Cells}`). Default `gap` when more than one size is produced, otherwise the Document's units as stored.
- **`--sizes`** accepts a comma list (`76mm,89mm,102mm`, `3in,3.5in,4in`) or a range `60-100mm:10`. **`--ring`** accepts `ISO:50-66:2`, `US:4-13:0.5`, `UK:J-Z`, `DE:15.9-21.0:0.3`; it requires a cylinder Source (a lattice wrapped round y; Polar Sources are not sized as rings yet) and defaults `--format 3mf`.
- **`--set path=value`** overrides any Document field by dotted path (`style.width=3mm`, `fabrication.kerf_mm=0.15`), validated against the schema; it is the generic escape hatch so the CLI needs no flag per Style field.
- **`--embed`** (default on for svg/png) embeds the Document per `05-format.md`; `--no-embed` for minimal files.
- **`--report`** writes the JSON Validation report to a path; `--json` prints it to stdout. `-o -` together with `--json` and no `--report` is a usage error.
- **Binary to a TTY** (`png`, `pdf`, `dxf` binary flavours, `stl`, `3mf`, `glb`) is refused with exit 1 unless `--force-tty`.
- **`watch`** forwards every `render` flag; `--once` renders and exits (for scripting the same flags); `--clear` clears the terminal between runs.
- **Spellings.** CLI values are short, the Document/report ids are 04's: `--purpose transfer` = `transfer_sheet`, `--purpose stencil` = `cut_stencil`, `--view stencil` = `stencil_preview`; every other Purpose and View is spelled the same in both places (review B8.4). `--format glb|tex` are CLI-level: `tex` is a Document export (`convert`), `glb` is reserved for M4 and has no `knotwork_fab::Format` variant yet (review B8.3).

**Implementation status (M0, 2026-10-25).** `knotwork-cli` 0.1 implements the subset below; `docs/reference/cli.md` and `knotwork <cmd> --help` (snapshotted in `crates/cli/tests/snapshots`) are the user-facing reference. Values that are parsed but not yet producible fail with exit 4 and name the milestone ("not available in this build (M2)").

| Command | Implemented in M0 | Later |
|---|---|---|
| `render` | `-o`; `--format svg\|png\|pdf\|dxf`; `--purpose screen\|print\|transfer\|stencil\|laser\|plotter\|cnc` (fabrication Purposes write dxf); `--profile`, `--material`, `--kerf` (M2-04/05/07); `--style`; `--view finished\|skeleton\|construction\|xray`; `--size` / `--cell`; `--under-gap none\|break` (Skeleton View: continuous or broken centrelines — the `<mm>` form is M2); `--dpi`; `--paper A5\|A4\|A3\|Letter\|Legal\|Tabloid\|WxHmm`; `--margin`; `--tile`; `--mirror`; `--no-scale-bar`; `--embed\|--no-embed`; `--force`; `--strict`; `--report`; `--force-tty` | `stl\|3mf\|glb` (M4); svg/png for `stencil\|laser\|plotter` (M2-06), `cnc` (M4), `solid\|chart` (M4); `--view stencil` (M2-06); `--order`, `--flatten`, `--layers`, `--set`, `--keep` (M2); `--weave-height` (M4) |
| `convert` | `--format knot\|json`; `--pretty\|--compact`; SVG/PNG input extracts the embedded Document | `--format tex` (M1-22); `--format-version`, `--strip` |
| `random` | `--seed`, `--grid`, `--density`, `--symmetry`, `--single-strand`, `--border`, `--filter tails,ladders,donuts,twists,sinks\|none`, `--print-seed`, `-o` | `--mask`, `--tries` |
| `analyze` | `--strands` (always in `--json`) | `--regions`, `--what-if`; `--pd-code` (M4-09) |
| `schema` | `document\|report\|preset` with `--kind style\|material\|profile`; `-o`; `--list` | `compact` |
| `compact` | `encode [--url [--base URL]]`; `decode <code\|url\|-> [-o]` | `--qr svg\|png` (M1-16) |
| `presets` | `list [--kind style\|paper\|purpose\|material\|profile]`; `show <id>` (bundled and user Style, Material and Profile presets with grades and "tested by"; papers; Purposes) | — |
| `check` | `--purpose`, `--profile`, `--material`, `--style`, `--size` / `--cell`, `--kerf`, `--frame-margin`, `--pencil-offset`, `--stencil`, `--strict`, `--force`, `--report` (M2-05); the `knot-report` 1.0.0 body | `--fix -o` (M2-10) |
| `batch`, `watch` | — | M2-09 |
| `import` | `--from ckm-url\|ascii\|compact\|knot`; `-o` | `--from tikz\|font` (M1-22), Knotter |

**Implementation status (M1/M2, 2026-10-26).** What `knotwork-cli` implements after M1-22, M2-01…M2-08 and M2-14 (`crates/cli/src/cli.rs`; `docs/reference/cli.md` is the user-facing reference):

| Command | Implemented | Later |
|---|---|---|
| `render` | everything of the M0 row, plus: `--purpose stencil` → Cut stencil SVG or DXF through `knotwork_fab::export` (validated, gated unless `--force`), `--view stencil` or `--format png` → the Stencil preview; `--purpose laser\|plotter` → SVG, PNG or DXF (M2-06); `--purpose cnc` → DXF only; Cut-stencil flags `--frame-margin <mm>` (default 15), `--pencil-offset <mm>` (default: the Material's calibration, else 0.30), `--repeat <mm>`, `--registration crosshair\|tick\|none` (default crosshair, only with `--repeat` or `--two-layer`; asking for a kind without a repeat places the 04 Q3 pair), `--two-layer` (writes `OUT_overs`, `OUT_unders`), `--mat-tiles` (writes `OUT_s01`, `OUT_s02`, …); Laser/Plotter flags `--order strand\|layer\|inner-first`, `--layers cut,score,engrave,registration`, `--engrave regions\|regions-a\|regions-b\|ribbons\|none` (default regions), `--score centrelines\|edges\|none` (default centrelines), `--pen-width <mm>` (default 0.35), `--under-gap none\|break\|<mm>` (the `<mm>` form: pen plotter stops the under line that far from the over line; laser `none` scores whole Centrelines); `--tool <id\|file>` (K01, M2-14) | `stl\|3mf\|glb`, `--purpose solid\|chart`, CNC svg (M4); `--flatten`, `--set`, `--keep`, `--weave-height` |
| `check` | `--purpose`, `--profile`, `--material`, `--style`, `--size` / `--cell`, `--kerf`, `--frame-margin` (default 15), `--pencil-offset`, `--stencil` (Laser: the cut is a through-cut stencil, so C01 runs), `--tool` (K01), `--strict`, `--force`, `--report`; prints the `knot-report` 1.0.0 document with `--json` | `--fix -o` (M2-10) |
| `convert` | `--format knot\|json\|tex` (TikZ `celtic`, M1-22; Grid Designs); `--pretty\|--compact` | `--format-version`, `--strip` |
| `import` | `--from ckm-url\|ascii\|compact\|knot\|tikz\|font\|knotter` (M1-22); `--keymap knots-zoo\|clanbadge` for `font`; `-o` | `--from svg` paths (M5) |
| `presets` | as M0, plus `--kind tool` (M2-14) | — |
| `schema` | as M0, plus `preset --kind tool` | `compact` |
| `batch`, `watch` | **in progress (M2-09)** — not in `cli.rs` on 2026-10-26 | — |
| `compact` | as M0 | `--qr svg\|png` (planned M1-16; the app's Share popover renders the QR through `knotwork_platform::qr_svg`, the CLI flag was not added) |
| `random`, `analyze` | as M0 | as M0 |

**Implementation status (M4, 2026-10-26).** `render --purpose chart` (M4-06, M4-07): pdf, svg, png or `--format txt` (word chart) of a Grid Design through `knotwork_fab::chart` and `export(.., Purpose::Chart, ..)` with Profile `chart_pdf`; flags `--mode cross|knit|bead-peyote|bead-brick|bead-loom`, `--gauge STxROWS` (default 22x30), `--bead-size DxL` (default 1.6x1.3), `--stitches CELL,RIBBON,GAP` (default: the Grid's `stitch`, else 6,2,1), `--no-backstitch`; cross stitch defaults to `--material aida_14` and refuses non-fabric Materials (exit 1); non-Grid Sources exit 2. `analyze --pd-code [--dialect knottheory|snappy|sage|raw]` (M4-09) prints the PD code instead of the report (exit 2 for Knots without one). `glb` remains unimplemented (exit 4).

**Implementation status (M4-01 … M4-03, 2026-10-26) — Solid.** `render --purpose solid --format 3mf|stl|obj|blender` (the mesh formats and `.py` imply the Purpose; with another Purpose they are a usage error) through `knotwork_fab::export(.., Purpose::Solid, ..)` with Profile `mesh_3mf`/`mesh_stl`/`mesh_obj` (chosen by format unless `--profile`), or `knotwork_fab::blender_script` for `blender` (informative report, never a gate). Flags (`SolidFlags`, shared by `render`, `batch` and `check`): `--section round|half-round|d|rect|rounded-rect`, `--thickness <mm>` (rect sections, default 0.8 × Width), `--weave-height <mm>` (default the section thickness), `--base-band <mm>`, `--mesh-resolution <mm>`; `render` and `check` add `--ring SYS:SIZE` (one size). A cylinder Source (lattice wrapped round y) with a ring size is resized through `ring_run_cells` (columns and cell; `--keep` as for sizes, default `gap`, which keeps Width and Gap); without one its strip gives the inner diameter; `--ring` on another Source exits 1 (`ring_needs_cylinder`); other Sources make flat pendants. The default Material is `silver_925`. The 3MF embeds the canonical Document (`application/vnd.knot+json`) unless `--no-embed`. `batch --ring` renders one Solid per size (default format 3mf, `--purpose` must be absent or `solid`): the Strand count is re-derived per size and every output entry carries `ring { system, size, inner_dia_mm }`, `cols` and the render's `solid` member (B5: ISO 50–66 by 2 → nine files). `check --purpose solid` reads `fabrication.specs.solid` (`ring`, `cross_section`, `thickness`, `weave_height`, `base_band`, `keep`) when flags are absent. Exit 2 for open Strands on a ring (`requires_closed_strands`) and for blocked exports.

**Implementation status (M4-04, M4-05, M4-08, 2026-10-26) — CNC, heightmap, shading, nesting.** `render --purpose cnc` (implied by `carbide_create`, `vcarve`, `easel`, `generic_cnc`; `generic_cnc` when no Profile is given) writes `svg` or `dxf` (layers `OUTLINE`, `VCARVE`, `INLAY_F`, `INLAY_M`) or a `png` preview of them through `knotwork_fab::export(.., Purpose::Cnc, ..)`; `--format png --heightmap` writes the relief heightmap instead (Profiles that accept png: `carbide_create`, `generic_cnc`; with svg/dxf `--heightmap` is ignored with a warning, so `batch --formats svg,png --heightmap` works). Flags (`CncFlags`, shared by `render`, `batch` and `check`): `--bit <deg>` (default 90), `--stock <mm>`, `--stop <mm>` (default Width/2), `--inlay <glue gap mm>`; `HeightmapFlags` (`render`, `batch`): `--heightmap`, `--px-per-mm` (10), `--grey-bits 8|16` (16), `--rounded`, and `--weave-height` (no longer warned about with `--heightmap`). The JSON body adds `bit_deg`, `stock_mm`, `width_mm`, `depths`, `layers`, `inlay`, `heightmap`. Laser `ShadingFlags` (`render`, `batch`, `nest`): `--shading none|hatch|crosshatch`, `--hatch-spacing` (0.5), `--hatch-angle` (45, negative allowed), `--hatch-inset` (0). New command **`knotwork nest IN… --bed ID|WxH [--copies N] [--spacing mm] [--margin mm] [--strategy bottom-left|shelf] [--no-rotate] [--profile] [--material] [--size] [--keep] [--kerf] [--engrave] [--score] [--shading …] [--format svg|dxf|png] -o OUT`** (envelope `knot.nest/1`): every input is rendered for its Profile's Purpose (laser, or plotter for cutting-plotter Profiles; default `generic_laser`), validated (its own bed fit aside), nested with `knotwork_fab::nest` and written one file per sheet (`OUT_s01.EXT`, … when several); a part that fits no sheet or fails validation exits 2 unless `--force`. `presets list --kind purpose` now lists `cnc` as available.

### 5.2 Platform behaviour by target

| Operation | Chromium (desktop/ChromeOS) | Firefox | Safari (macOS, iPad) | Native (Win/macOS/Linux) |
|---|---|---|---|---|
| Open dialog | `showOpenFilePicker` → Handle retained | `<input type=file>` (via `rfd`); no Handle | same as Firefox | `rfd::AsyncFileDialog::pick_file` |
| Save in place | `handle.createWritable()` → `InPlace` | not possible → `Downloaded` | not possible → `Downloaded` | atomic write to path → `InPlace` |
| Save as / export | `showSaveFilePicker` → `Saved(Handle)` | `<a download>` → `Downloaded` | `<a download>` → `Downloaded` | `rfd` save dialog → write |
| Autosave | IndexedDB (`idb`) | IndexedDB | IndexedDB (7-day eviction risk noted in UI) | `recovery/<slot>.knot` in data dir |
| Recent | names + Handles in IndexedDB; `requestPermission` on reopen | names only | names only | paths in `recent.json` in data dir |
| Drag-drop open | DataTransfer files | same | same | tao `FileDrop` event paths |
| File association | PWA `file_handlers` + `launchQueue` | — | — | OS association from bundle metadata |
| Clipboard text | Clipboard API | Clipboard API | Clipboard API (user gesture) | `arboard` |
| Clipboard SVG | `ClipboardItem{image/svg+xml,text/plain}` | `text/plain` only (`clipboard_svg=false`) | `text/plain` only | `arboard` text |
| Clipboard PNG | `ClipboardItem{image/png}` | yes (127+) | yes | `arboard::ImageData` (PNG decoded to RGBA) |
| Print PDF | blob URL in hidden `<iframe>`, `contentWindow.print()` | same (pdf.js) | opens PDF in new tab; `print_pdf_inline=false` | temp file + system viewer (`open`/`xdg-open`/`start`) |
| Print page | `window.print()` | same | same | Unsupported (app may use Dioxus `eval`) |
| Share | Web Share on Windows/ChromeOS/Android; else copy | Android only; else copy | Web Share | copy to clipboard (`Copied`) |
| Offline | service worker | service worker | service worker | always |
| Prefs | localStorage | localStorage | localStorage | `prefs.json` in config dir |

Feature detection is per call, not per session: the same page may lose FS Access inside a cross-origin iframe or after a permission revocation, and the outcome enum tells the app what actually happened.

## 6. Behaviour specifications

### 6.1 Save flow state machine

```
          open/new                 edit                    save (in place ok)
 ┌──────┐ ───────▶ ┌────────┐ ───────────▶ ┌──────────┐ ─────────────────────▶ Saved(handle)
 │ none │          │ Saved  │              │ Modified │                              │ edit
 └──────┘          │(handle)│ ◀──────────  │ (handle?)│ ──── save_as, Saved ───────▶ Saved(new handle)
                   └────────┘              └──────────┘ ──── save, Downloaded ─────▶ DownloadedCopy{name}
                      ▲                          ▲                                        │ edit
                      │ Untitled ──edit──▶ Modified(None)                                 ▼
                      │                                                     Modified(None) with last_name
```

- `Untitled` has no Handle; Save behaves as Save As.
- `save` with a Handle whose `can_save_in_place()` is false (web without FS Access, or a dropped file) behaves as `save_as(handle.name())`, which on Firefox/Safari downloads with the same name. The browser may append ` (1)`; the title shows `name — downloaded copy`.
- `DownloadedCopy` is treated as saved for autosave purposes (slot cleared) but keeps `can_save_in_place=false`, so the next Save downloads again.
- The app owns the state machine; `knotwork-platform` only returns outcomes. Every outcome except `Cancelled` updates the recent list.

### 6.2 Autosave and recovery

- Timer: every **30 s** (pref `autosave.interval_s`, 0 disables), only when the state is `Modified` and the bytes differ from the last autosave; also 2 s after the last edit on web `visibilitychange`/`pagehide`.
- Slot = Document id. Stored: bytes, `saved_at`, origin name, origin Handle (Chromium), app version. Cap 10 slots, 20 MB each, oldest evicted.
- On start the app calls `list_recoverable()`; for each slot newer than its origin's last save (or with unknown origin) it shows one prompt: **Recover**, **Discard** (clears slot), **Keep for later**.
- Cleared on: successful `InPlace`/`Saved`/`Downloaded`, Discard, and "Close without saving" (open question 2).
- Privacy: autosave never leaves the device; the web build requests `navigator.storage.persist()` once; on Safari the UI warns that unsaved work may be evicted after seven days of disuse.
- Autosave is never shown as "saved": the window title keeps the modified marker; after the first autosave of a never-saved Document on web a persistent "Download your file" bar appears (NFR-03).

### 6.3 Atomic native writes

Write to `<name>.knot.tmp-<random6>` in the target directory; `sync_all`; `rename` over the target (`std::fs::rename` replaces on Windows via `MOVEFILE_REPLACE_EXISTING`); copy the original's permissions beforehand where the platform supports it; on failure delete the temp file and return `Error::Io`. Autosave files in the data dir use the same routine. No `.bak` is kept (open question 5).

### 6.4 Recent files

- Native: `recent.json` in the data dir (`directories::ProjectDirs::from("", "knot", "knot")`), max 20 entries `{path, name, last_opened}`, most recent first; entries are not pruned on write but shown greyed when the path no longer exists; `forget_recent(None)` empties the file. Pref `recent.enabled=false` disables writing (privacy).
- Web: IndexedDB store `recent` with `{name, handle?, last_opened}`; Chromium stores `FileSystemFileHandle` (structured-cloneable). Reopening calls `requestPermission({mode:"readwrite"})` through `js_sys::Reflect` (the method is unstable in `web-sys`); denial degrades the Handle to open-only.

### 6.5 Drag-drop and file association

- Proposed MIME: **`application/vnd.knot+json`**, extension `.knot`; registration with IANA is intended but not required for the desktop association (open question 3).
- Accepted drops: `.knot`; `.svg`/`.png` containing an embedded Document (extracted via `knotwork-format`); other `.svg`/`.png`/`.jpg` are offered as underlay; anything else is rejected with a message.
- Desktop bundle metadata declares the association; the app receives the path as argv on first launch and as a tao event when the app is already running (single-instance). Web PWA manifest declares `file_handlers` for `.knot`; Chromium delivers the file through `launchQueue`, which the web store exposes as `OpenHint::Launch`.

### 6.6 Clipboard formats

`write_svg` writes, in one `ClipboardItem`, `image/svg+xml` and `text/plain` (the same markup); if the browser rejects the SVG type (Firefox, Safari), it writes `text/plain` only and `clipboard_svg=false` tells the UI to label the action "Copy SVG code". Inkscape ≥ 1.1 and Affinity Designer paste SVG text as objects. `write_png` writes `image/png`; natively the PNG is decoded with the `png` crate into RGBA for `arboard`. `read_text` is used for pasting a Compact code or celtic-knot-maker URL; on Safari it requires a user gesture and may return `PermissionDenied`.

### 6.7 Print path

`knotwork-fab` produces the PDF (true scale, scale bar, tiling); the app calls `Printer::print_pdf`. Web: `Blob` → object URL → hidden `<iframe>`; on `load`, `contentWindow.print()`; the URL is revoked after `afterprint` or 60 s. Safari does not reliably print PDFs in iframes, so `print_pdf_inline=false` and the PDF opens in a new tab with instructions. Native: write `knot-print-<id>.pdf` to the OS temp dir and open it with the default viewer; the file is deleted on next launch. In every path the UI shows "Print at 100 % (Actual size); do not fit to page" and points to the 100 mm bar (TR-13, UC-05). `print_current_page` exists for the construction-sheet CSS print route on web only.

### 6.8 Share

`Share::url` returns `<base>#k=<compact>`; the fragment never reaches a server.
The browser uses the current origin and path. Native `share.base_url` and
`knotwork compact encode --url` default to `https://studio.knotwork.cc/`.
`share()` uses `navigator.share` when `navigator.canShare` accepts the payload;
otherwise it copies the URL and returns `Copied` so the UI can say "Link copied".
`qr_svg` uses the `qrcode` crate (error correction M, quiet zone 4); `qr_png`
is not implemented. A closed unmasked 20×20 Grid has 760 Pivots, 254 body
characters and a 263-character Compact code (05 §6.3). The default URL is
294 bytes. Longer links may exceed QR capacity.

### 6.9 Offline and PWA

- `sw.js` in `/public`; on install it precaches `index.html`, the `.wasm`, the JS glue, CSS, fonts and the asset manifest emitted by `dx` (all content-hashed).
- Strategy: cache-first for hashed assets (immutable); network-first with cache fallback for `index.html` and `manifest.webmanifest`; no runtime caching of anything else; **no cross-origin requests exist** in the build (NFR-02).
- Versioning: `knot-<encoded scope path>-<build-id>`. A new worker waits for consent before `skipWaiting`. Only the accepting tab reloads. Active old tabs retain their caches for lazy modules; collection waits until no live client needs the older build.
- Works in a plain tab (PWA installation may be blocked). The [two-build test](../../apps/studio/tests/e2e/offline.ts) uses Chromium over CDP to verify offline reloads, editing, downloads, failed installs and upgrades with two tabs open.

### 6.10 CLI pipeline

```
parse (clap) → resolve Input → read bytes (file | stdin | compact) → knotwork_format::load (detect .knot | embedded SVG/PNG | compact)
→ migrate → apply --set / --size / --keep / --style → knotwork_core::build (Design → Scaffold → Knot)
→ knotwork_geom::lay_out (Knot, Style, Purpose) → knotwork_fab::emit (Scene, Purpose, Profile, Material) → Artifact + Validation report
→ gate (errors? --force? --strict?) → write (atomic to path | stdout) → report (stderr text | --json stdout | --report file)
```

`knotwork-cli` performs each arrow by calling one public function of the owning crate; no geometry, topology or validation code lives in the CLI. `batch` reuses the Knot across sizes (topology is size-independent) unless `--ring` with `--keep gap|width` changes the repeat count, in which case the Design is rebuilt per size; Artifacts are produced in a `rayon` pool (`--jobs`, default = cores) and written as they finish; the summary report lists one entry per output in deterministic (input order) sequence.

### 6.11 Determinism

`knotwork random` always echoes `seed: <n>` on stderr (and in `--json`); with no `--seed` a seed is drawn from OS entropy once and echoed, so any run is reproducible. The Document records `generation: { seed, core_version }` (format spec). `--print-seed` prints only the seed and exits 0 (for scripts). The CLI never introduces nondeterminism: no `HashMap` iteration, no timestamps in output unless `--set meta.created=now` is requested; `{date}` in filenames does not enter the bytes. The contract (ADR 0006): same seed + same `knotwork-core` minor version → identical Document bytes on x86_64, aarch64 and wasm32.

### 6.12 Exit codes and JSON

| Exit | Meaning | Examples |
|---|---|---|
| 0 | success (warnings allowed unless `--strict`) | Artifact written; `--force` applied |
| 1 | usage | unknown flag, bad `--size`, conflicting Purpose/Profile, unknown template token, binary to TTY |
| 2 | validation | Validation report has errors and no `--force`; `--strict` with warnings; compact encode of a non-Grid Design |
| 3 | I/O or input | file not found, unreadable Document, unsupported `format_version`, no embedded Document, bad URL |
| 4 | internal | panic caught at the edge, unsupported Purpose in this build (missing feature) |

Clap's default usage code (2) is remapped to 1; `--help`/`--version` exit 0. Human output goes to stderr; with `--json`, stdout carries exactly one JSON document (or NDJSON for `watch`/`batch` progress) using the envelope of §4.2. On failure the envelope is `{ "schema": "knot.error/1", "ok": false, "exit": 3, "error": { "code": "input_not_found", "message": "...", "details": {} } }`. Report bodies: `analyze` → `{ input, design: {kind, cols, rows, breaks, masks, border}, knot: { strands, open_strands, crossings, regions, shadow_components, validity, gcd: {cols, rows, gcd, predicted_strands, matches} | null, parity_ok, euler_ok, strand_list: [{id, crossings, passes, closed, route_steps, length_cells, length_mm, fingerprint}] } }` (as implemented in M0; `docs/reference/cli.md` lists every command's body); `check` (M2) → the Validation report itself, i.e. the `knot-report` 1.0.0 document of 04 §6.9 / 05 §6.8 (`{ purpose, profile, material, size_mm, summary, issues: [Issue] }`, severities `error | warning | note`) — no separate `errors`/`warnings` arrays (review B6.1). `knotwork schema report` publishes the report schema; the per-command envelopes `knot.<cmd>/1` are documented, not schema-published, in M0.

### 6.13 Progress and verbosity

`-q` errors only; default: one summary line per output on stderr; `-v` info (timings per stage); `-vv` debug. `tracing` to stderr, never stdout. `batch`/`watch` show a plain progress line when stderr is a TTY and `--color` allows; `--json` switches progress to NDJSON events `{ "event": "rendered", "output": "...", "ok": true, "ms": 41 }`. `NO_COLOR` is honoured.

### 6.14 Size runs

`--sizes` produces one Artifact per size through `knotwork_fab::batch::size_run(base: &SizeBase, sizes, keep) -> Vec<SizeStep>` (04 §5; numbers only, because fab may not depend on knotwork-format); the CLI rewrites the Document's Style and Source from each `SizeStep` per §5.1 `--keep`. `--ring SYS:FROM-TO:STEP` expands through the ring tables in `knotwork-fab` to inner diameters; the inner diameter is a hard constraint (never scaled); for `--keep gap|width` the repeat count is recomputed and the resulting strand count reported per size (UC-10, Ingrid). Each output is validated independently; the run exits 2 if any output fails without `--force`, but all passing outputs are still written.

## 7. Implementation decisions

- **Async traits.** `#[async_trait(?Send)]` on all platform traits so `Rc<dyn Trait>` works; native implementations run small blocking `std::fs` calls inline inside the future (Documents are kilobytes to a few megabytes) and use `rfd::AsyncFileDialog` for dialogs. No `tokio` dependency in `knotwork-platform`; the host executor is the app's.
- **cfg split.** `knotwork_platform::web` (`cfg(target_arch = "wasm32")`), `knotwork_platform::native` (otherwise), `knotwork_platform::memory` (always; the fake used in tests and in the app's test builds). `Platform::detect()` is the only place with `cfg`.
- **Web stack.** `web-sys` 0.3 with explicitly listed features (`Blob`, `Url`, `HtmlAnchorElement`, `FileSystemFileHandle`, `FileSystemWritableFileStream`, `Clipboard`, `ClipboardItem`, `HtmlIFrameElement`, `DataTransfer`); unstable members (`requestPermission`, `launchQueue`, `canShare`) via `js_sys::Reflect`, no `web_sys_unstable_apis` cfg. `gloo-file` for `ObjectUrl`/download; `gloo-storage` for prefs; `idb` 0.6 with database `knot` v1, stores `autosave` and `recent`; `rfd` 0.17 for the open picker on non-Chromium. FS Access is detected per call with `Reflect::has(window, "showSaveFilePicker")`.
- **Native stack.** `rfd` 0.17 (Linux: XDG portal backend, no GTK dev headers); `std::fs` with temp+rename; `directories` for config/data dirs; `arboard` 3.7; `png` for PNG→RGBA; `open` for launching the PDF viewer.
- **No Dioxus.** `knotwork-platform` exposes `DroppedFile`/`LaunchFile` constructors that take `web_sys::File` (web) or `PathBuf` (native); the app's event handlers convert and call the trait.
- **CLI.** `clap` 4 derive with `value_parser` types for sizes/lengths (`Length` from `knotwork-fab` units); `anyhow` only in `main` to attach context before mapping to `Exit`; every other function returns typed errors. `notify` for `watch`, `rayon` for `batch`, `tracing-subscriber` for logs, `serde_json` for envelopes. No algorithm, no geometry, no validation in the binary.
- **Installation.** With Rust 1.92 or newer, run `cargo install --locked knotwork-cli` for the published CLI or `cargo install --locked --path crates/cli` from the workspace root for a local build.
- **Privacy.** No telemetry, no update checks, no network in `knotwork-cli` or `knotwork-platform`; the only URLs produced are share links the user asks for.
- **Logging.** `tracing` in both crates; the app installs a console subscriber on web.

## 8. Testing decisions

- **Contract tests.** `knotwork_platform::contract::run_document_store(store)` is a generic suite (open-after-save round-trip, save_as updates the Handle, autosave/recover/clear, recent ordering and cap, export outcome kinds, cancellation returns `None`/`Cancelled`) run against `MemoryStore` and, natively, a `NativeStore` rooted in a `tempfile::TempDir` with dialogs replaced by a scripted `DialogDriver`. The same pattern covers `Prefs` and `Clipboard` (clipboard skipped headless).
- **Web.** Studio browser checks cover downloads, IndexedDB recovery and offline reloads (09 §5).
- **Offline.** Playwright: load, go offline, reload, open fixture, export PDF; assert zero network requests after load.
- **CLI help snapshots.** `insta` snapshots of `knotwork --help` and every `knotwork <cmd> --help`.
- **Golden outputs.** `assert_cmd` runs against `docs/spec/fixtures/<format_version>/<name>/` (09 §2): `knotwork render plait-2x3.knot -o -` equals the S3 golden SVG byte-for-byte; `--format png` pixel-equal via `resvg`; `--profile lightburn` passes the Profile validator; `--view skeleton --order strand` has path count = strand count.
- **Exit codes.** One test per code: unknown flag → 1; `check` on the island fixture (`stencil-plait-4x4-pet190` at Gap 0 with no outline, 04 §8) → 2 and 0 with `--force`; missing file → 3; `--format 3mf` without `mesh` feature → 4.
- **Determinism.** CI compares SHA-256 hashes of `knotwork random --seed 42 --grid 12x8 --density 0.3` output and an unembedded fixture SVG across Linux, macOS and Windows.
- **JSON schema.** Every `--json` output in the suite is validated against `knotwork schema report` with the `jsonschema` crate.
- **Size runs.** `--sizes 76mm,89mm,102mm --keep gap` → three files; parsed SVG `width` attributes match; Gap measured in the Scene is 2.00 ± 0.05 mm each; filenames match the template.
- **Watch.** Native-only test spawns `knotwork watch --once` then a real watch, touches the input, asserts a second NDJSON event within 2 s.

## 9. Out of scope

Dioxus components, hooks and `eval` scripts (07); the server, render API and share-link storage (M6); Document schema, embedding and importer internals (05); validation rules, Profiles, Materials, kerf, bridges, ring tables, PDF tiling (04); the editor's undo model; a system share sheet on desktop; OPFS-backed autosave; CRDT sync; HPGL or G-code emission (vpype/CAM do that); mobile-specific file handling.

## 10. Open questions

1. **Autosave interval.** Proposed default 30 s with a 2 s debounce on hide/unload; pref `autosave.interval_s`. Alternative: 10 s on web only.
2. **Clearing the slot on "Close without saving".** Proposed: clear it (the user chose to discard). Alternative: keep for one more start as a safety net.
3. **MIME type.** Proposed `application/vnd.knot+json` and `.knot`; register with IANA when the format reaches 1.0. Alternative: `application/x-knot+json` (unregistered, discouraged by RFC 6648).
4. **Recent files store paths.** Proposed: yes on desktop (names + paths, local only, `recent.enabled` pref to disable); web stores names and, on Chromium, Handles.
5. **Backup copies on native save.** Proposed: none; atomic rename is sufficient. Alternative: keep `<name>.knot~` for one generation.
6. **Embed the Document in SVG by default in the CLI.** Proposed: **yes** (`--no-embed` to opt out), matching the app; profiles that forbid metadata (Cricut) strip it automatically.
7. **PNG default DPI.** Proposed **300**; `--size 512px` implies pixel sizing regardless.
8. **`--size` semantics.** **Decided (persona review 2026-10-24):** `--size` is physical and unit-mandatory (single length = longest side; `WxH` = fit inside; `px` = pixels); `--cell` = cell pitch; `--grid CxR` = cell counts. The alternative (single length = cell size) is rejected; it is what the fit-to-field wizard answers interactively.
9. **Default `--keep` for single renders.** Proposed: respect the Document's stored units; `gap` only when more than one size is produced.
10. **Autosave backend on web.** Proposed IndexedDB everywhere for v1 (works in all three engines from the main thread); OPFS later if size or speed demands.
11. **Native print.** Proposed: open the PDF in the system viewer and let the user print. Alternative: Windows `ShellExecute "print"` verb and macOS `lpr` for a one-click path.
12. **Share base URL on desktop.** Proposed: the published web origin baked in at build time, overridable by pref `share.base_url`.
13. **Clap usage exit code.** Proposed: remap clap's 2 to 1 to keep "2 = validation" unambiguous. Alternative: adopt clap's convention and move validation to 3, I/O to 4, internal to 5.
