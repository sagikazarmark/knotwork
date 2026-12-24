//! Command-line grammar, clap 4 derive.

use std::path::PathBuf;

use clap::{ArgAction, Args, Parser, Subcommand, ValueEnum};

use crate::units::{GridSize, SizeItem, SizeSpec, parse_grid, parse_positive_mm, parse_ring, parse_size, parse_sizes};

/// Text appended to `knotwork --help`.
pub const EXIT_CODES: &str = "\
Exit codes:
  0  success (warnings allowed)
  1  usage: unknown flag, bad value, unitless --size, binary output to a terminal
  2  validation: export blocked by the Validation report, non-Grid compact or TikZ export
  3  I/O or input: file not found, unreadable Document, nothing embedded, bad code or URL
  4  internal: panic, or a Purpose/format not available in this build

Inputs: a .knot file, an SVG/PNG with an embedded Document, `-` (stdin) or
`compact:<CODE>`. Outputs: a path or `-` (stdout). Human messages go to stderr;
with --json, stdout carries exactly one JSON envelope.";

/// Design, render, analyse and share Celtic knotwork.
#[derive(Parser, Debug)]
#[command(name = "knotwork", bin_name = "knotwork", about, after_help = EXIT_CODES, max_term_width = 100)]
pub struct Cli {
    /// Global options.
    #[command(flatten)]
    pub global: Global,
    /// The command.
    #[command(subcommand)]
    pub cmd: Command,
}

/// Flags accepted before or after the subcommand.
#[derive(Args, Debug, Clone)]
pub struct Global {
    /// Print one JSON envelope on stdout instead of human output
    #[arg(long, global = true, help_heading = "Global options")]
    pub json: bool,
    /// Errors only on stderr
    #[arg(short, long, global = true, conflicts_with = "verbose", help_heading = "Global options")]
    pub quiet: bool,
    /// More detail on stderr (-v info with timings, -vv debug)
    #[arg(short, long, global = true, action = ArgAction::Count, help_heading = "Global options")]
    pub verbose: u8,
    /// Colour human output on stderr (NO_COLOR is honoured)
    #[arg(long, global = true, value_enum, default_value_t = ColorChoice::Auto, value_name = "WHEN", help_heading = "Global options")]
    pub color: ColorChoice,
    /// Directory of user preset files (*.style.json, *.material.json, *.profile.json)
    #[arg(
        long,
        global = true,
        env = "KNOTWORK_PRESETS",
        hide_env_values = true,
        value_name = "DIR",
        help_heading = "Global options"
    )]
    pub presets_dir: Option<PathBuf>,
    /// Pattern pack folder whose Zoomorph glyphs (heads/*.json) Designs may use (repeatable; later packs shadow earlier ones)
    #[arg(long = "pack", global = true, value_name = "DIR", help_heading = "Global options")]
    pub packs: Vec<PathBuf>,
}

/// When to colour stderr.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ColorChoice {
    /// When stderr is a terminal and NO_COLOR is unset
    Auto,
    /// Always
    Always,
    /// Never
    Never,
}

/// The subcommands.
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Render a Document to SVG, PNG or PDF
    Render(RenderArgs),
    /// Migrate or rewrite a Document; extract one embedded in an SVG or PNG
    Convert(ConvertArgs),
    /// Generate a seeded random Grid Design
    Random(RandomArgs),
    /// Report Strands, Crossings, Regions, Validity and the gcd prediction
    Analyze(AnalyzeArgs),
    /// Fit a Border's Units to a length: repeat counts, cell pitch, stretch or spacer
    Fit(FitArgs),
    /// Validate a Design for a Purpose, Profile and Material (the Validation report)
    Check(CheckArgs),
    /// Print a JSON Schema (document, report, preset)
    Schema(SchemaArgs),
    /// Encode or decode Compact codes and share links
    #[command(subcommand)]
    Compact(CompactCmd),
    /// List and show bundled and user Presets
    #[command(subcommand)]
    Presets(PresetsCmd),
    /// Import a Design from another tool's format
    Import(ImportArgs),
    /// Render many sizes, Profiles and formats at once (size runs, ring runs)
    Batch(BatchArgs),
    /// Lay several Designs (and copies) out on a laser bed or cutter mat: one file per sheet
    Nest(NestArgs),
    /// Re-render a Document whenever it is saved
    Watch(WatchArgs),
    /// Print a worksheet (dot grid, Bain's steps, Breaks, answer key) as a true-scale PDF
    Worksheet(WorksheetArgs),
    /// Make, validate, build, inspect, install and remove Pattern packs (Templates, Presets, lessons, exercises, corpus)
    #[command(subcommand)]
    Pack(PackCmd),
    /// List and show Zoomorph glyphs: the built-in heads, tails and feet and those of --pack folders
    #[command(subcommand)]
    Glyphs(GlyphsCmd),
    /// Fill a closed outline (SVG or JSON points, mm) with a boundary-following Free-graph Design
    Fill(FillArgs),
    /// Print the licences of what this binary bundles: the typeface embedded in worksheet PDFs (OFL-1.1)
    Licences,
}

/// Output file types of `render`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum RenderFormat {
    /// SVG in mm (default)
    Svg,
    /// PNG at --dpi
    Png,
    /// True-scale PDF (Print or Transfer sheet)
    Pdf,
    /// DXF: R13 flat (Silhouette) or 2000 layered, per the Profile
    Dxf,
    /// Binary STL mesh in mm (`--purpose solid`)
    Stl,
    /// 3MF mesh, unit millimeter, with the Document embedded (`--purpose solid`)
    #[value(name = "3mf")]
    ThreeMf,
    /// OBJ mesh with a `# units mm` comment (`--purpose solid`)
    Obj,
    /// Blender hand-off: a Python script that builds bevelled Bezier curves in mm (`--purpose solid`)
    Blender,
    /// glTF binary (not yet)
    Glb,
    /// Word chart text (`--purpose chart`): `Row 1: 3 A, 2 B, …` with the key
    Txt,
    /// TikZ: a Document-level export, use `knotwork convert`
    Tex,
    /// Layered Photoshop document: named layers (background, regions, outline, fills per colour, shading, stencil-line, guides) at --dpi
    Psd,
    /// The per-layer PNGs of a layered export in one zip (01-background.png, …)
    Zip,
    /// Animated GIF (`--anim`; one global palette)
    Gif,
    /// Animated PNG (`--anim`)
    Apng,
}

impl RenderFormat {
    /// File extension (without the dot): the name, `py` for the Blender script.
    pub const fn ext(self) -> &'static str {
        match self {
            RenderFormat::Blender => "py",
            RenderFormat::Apng => "png",
            f => f.name(),
        }
    }

    /// Name as typed.
    pub const fn name(self) -> &'static str {
        match self {
            RenderFormat::Svg => "svg",
            RenderFormat::Png => "png",
            RenderFormat::Pdf => "pdf",
            RenderFormat::Dxf => "dxf",
            RenderFormat::Stl => "stl",
            RenderFormat::ThreeMf => "3mf",
            RenderFormat::Obj => "obj",
            RenderFormat::Blender => "blender",
            RenderFormat::Glb => "glb",
            RenderFormat::Txt => "txt",
            RenderFormat::Tex => "tex",
            RenderFormat::Psd => "psd",
            RenderFormat::Zip => "zip",
            RenderFormat::Gif => "gif",
            RenderFormat::Apng => "apng",
        }
    }

    /// From a file extension.
    pub fn from_ext(ext: &str) -> Option<RenderFormat> {
        Some(match ext.to_ascii_lowercase().as_str() {
            "svg" => RenderFormat::Svg,
            "png" => RenderFormat::Png,
            "pdf" => RenderFormat::Pdf,
            "dxf" => RenderFormat::Dxf,
            "stl" => RenderFormat::Stl,
            "3mf" => RenderFormat::ThreeMf,
            "obj" => RenderFormat::Obj,
            "py" => RenderFormat::Blender,
            "glb" => RenderFormat::Glb,
            "txt" => RenderFormat::Txt,
            "tex" => RenderFormat::Tex,
            "psd" => RenderFormat::Psd,
            "zip" => RenderFormat::Zip,
            "gif" => RenderFormat::Gif,
            "apng" => RenderFormat::Apng,
            _ => return None,
        })
    }
}

/// The declared intent of an export.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum PurposeArg {
    /// On-screen display (default for svg/png)
    Screen,
    /// True-scale print (default for pdf)
    Print,
    /// Transfer sheet: ribbon edges at a fixed line weight
    Transfer,
    /// Cut stencil (check, svg, dxf and the stencil preview)
    Stencil,
    /// Laser (check and dxf)
    Laser,
    /// Pen plotter / drag knife (check and dxf)
    Plotter,
    /// CNC: ribbon outlines, stopped V-carve centrelines and inlay pairs (svg, dxf) or a relief heightmap (png)
    Cnc,
    /// 3D solid: a ring or pendant mesh (3mf, stl, obj) or Blender curves
    Solid,
    /// Stitch, knitting or bead chart of a Grid Design (pdf, svg, png, txt)
    Chart,
}

impl PurposeArg {
    /// Name as typed.
    pub const fn name(self) -> &'static str {
        match self {
            PurposeArg::Screen => "screen",
            PurposeArg::Print => "print",
            PurposeArg::Transfer => "transfer",
            PurposeArg::Stencil => "stencil",
            PurposeArg::Laser => "laser",
            PurposeArg::Plotter => "plotter",
            PurposeArg::Cnc => "cnc",
            PurposeArg::Solid => "solid",
            PurposeArg::Chart => "chart",
        }
    }
}

/// A mock preview: the design as it would look made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum PreviewArg {
    /// Painted on a rough plaster wall
    Wall,
    /// Worked as a chart in thread or beads (Grid Designs; --mode, --stitches, --material)
    Stitched,
    /// Carved or cut from the relief heightmap (--finish)
    Engraved,
}

/// The material look of `--preview engraved`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum FinishArg {
    /// Carved hardwood
    Wood,
    /// Brushed metal
    Metal,
}

/// An animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum AnimArg {
    /// Strand after Strand
    RevealStrand,
    /// Crossing after Crossing, the weave appearing
    RevealCrossing,
    /// The whole knot with a marker running along every Strand
    Travel,
}

/// Thermal printer media.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ThermalMediaArg {
    /// 8.5 in roll, 208.6 mm printable, pieces up to 2531.5 mm
    Roll,
    /// Letter thermal stencil sheets
    Letter,
    /// A4 thermal stencil sheets
    A4,
}

/// A way of drawing the Scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ViewArg {
    /// Ribbons, outlines and under-gaps
    Finished,
    /// Centrelines only
    Skeleton,
    /// Dots, Breaks and faint bands
    Construction,
    /// Finished plus the hidden under passes
    Xray,
    /// Stencil preview
    Stencil,
}

impl ViewArg {
    /// Name as typed.
    pub const fn name(self) -> &'static str {
        match self {
            ViewArg::Finished => "finished",
            ViewArg::Skeleton => "skeleton",
            ViewArg::Construction => "construction",
            ViewArg::Xray => "xray",
            ViewArg::Stencil => "stencil",
        }
    }
}

/// Under-gap handling of centrelines (Skeleton view, plotter pen, laser score):
/// `none`, `break` or a length (`0.8mm`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UnderGapArg {
    /// One continuous path per Strand (plotter friendly)
    None,
    /// Break the centreline at every under-crossing
    Break,
    /// Pen plotter: stop the under line this many mm short of the over line
    Mm(f64),
}

/// Path order of fabrication output (`--order`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum OrderArg {
    /// By Strand (plotter pens; laser cuts as laid out)
    Strand,
    /// Layer by layer, in Scene order
    Layer,
    /// Inner contours and Strands first, the enclosing ones last
    InnerFirst,
}

/// What a laser engraves (`--engrave`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum EngraveArg {
    /// Every enclosed Region (the background between Ribbons)
    Regions,
    /// Regions of chequerboard parity A only
    RegionsA,
    /// Regions of chequerboard parity B only
    RegionsB,
    /// The ribbon bodies
    Ribbons,
    /// Nothing
    None,
}

/// What a laser scores (`--score`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ScoreArg {
    /// Centrelines (broken at under-crossings unless --under-gap none)
    Centrelines,
    /// Ribbon edges (a swivel-knife or V-tool guide)
    Edges,
    /// Nothing
    None,
}

/// Registration marks of a Cut stencil (`--registration`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum RegistrationArg {
    /// Crosshair cut as two slots (6 mm arms)
    Crosshair,
    /// A ⌀ 2 mm hole for a pencil tick
    Tick,
    /// No marks
    None,
}

/// `knotwork render`.
#[derive(Args, Debug, Clone)]
#[command(after_help = "Format comes from --format, else the output extension, else svg.\n\
--size is physical and needs a unit: 89mm, 3.5in, 9cm, 89x60mm (fit inside), 512px (png only).")]
pub struct RenderArgs {
    /// Input: .knot, SVG/PNG with an embedded Document, `-` or `compact:<CODE>`
    #[arg(value_name = "IN")]
    pub input: String,
    /// Output path, or `-` for stdout [default: stdout]
    #[arg(short, long, value_name = "OUT")]
    pub output: Option<String>,
    /// Output format [default: from the output extension, else svg]
    #[arg(long, value_enum)]
    pub format: Option<RenderFormat>,
    /// Purpose [default: implied by --profile; else screen for svg/png, print for pdf, laser for dxf]
    #[arg(long, value_enum)]
    pub purpose: Option<PurposeArg>,
    /// Profile: a bundled id (lightburn, cricut_12x12, silhouette_dxf, …) or a *.profile.json file
    #[arg(long, value_name = "ID|FILE")]
    pub profile: Option<String>,
    /// Material: a bundled id (pet_190, ply_3, …) or a *.material.json file
    #[arg(long, value_name = "ID|FILE")]
    pub material: Option<String>,
    /// Laser kerf in mm [default: the Material's]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub kerf: Option<f64>,
    /// Laser/plotter: path order [default: inner-first for laser cuts, strand for pens]
    #[arg(long, value_enum)]
    pub order: Option<OrderArg>,
    /// Laser/plotter: operation layers to write, a comma list of cut, score, engrave, registration [default: all]
    #[arg(long, value_parser = parse_layers, value_name = "LIST")]
    pub layers: Option<knotwork_fab::LayerSelection>,
    /// Laser: what the engrave layer fills
    #[arg(long, value_enum, default_value_t = EngraveArg::Regions)]
    pub engrave: EngraveArg,
    /// Laser: what the score layer carries
    #[arg(long, value_enum, default_value_t = ScoreArg::Centrelines)]
    pub score: ScoreArg,
    /// Plotter: pen line width in mm
    #[arg(long, default_value_t = 0.35, value_parser = parse_positive_len, value_name = "MM")]
    pub pen_width: f64,
    /// Tool the result is worked with: a bundled id (swivel_knife, v_tool_60_6, …) or a *.tool.json file (check K01)
    #[arg(long, value_name = "ID|FILE")]
    pub tool: Option<String>,
    /// Stencil: Frame margin in mm [default: 15]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub frame_margin: Option<f64>,
    /// Stencil: pencil offset in mm [default: the Material's calibration, else 0.30 for a 0.5 mm pencil]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub pencil_offset: Option<f64>,
    /// Stencil: repeat length L of a Border; registration marks L apart
    #[arg(long, value_parser = parse_positive_len, value_name = "MM")]
    pub repeat: Option<f64>,
    /// Stencil: registration mark kind [default: crosshair, only with --repeat or --two-layer]
    #[arg(long, value_enum)]
    pub registration: Option<RegistrationArg>,
    /// Stencil: also write an overs/unders two-layer set (OUT_overs, OUT_unders)
    #[arg(long)]
    pub two_layer: bool,
    /// Stencil: split across the Profile's mat when too large (OUT_s01, OUT_s02, …)
    #[arg(long)]
    pub mat_tiles: bool,
    /// Style: a Preset id (`knot.bold`) or a *.style.json file [default: the Document's Style]
    #[arg(long, value_name = "PRESET-ID|FILE")]
    pub style: Option<String>,
    /// View
    #[arg(long, value_enum, default_value_t = ViewArg::Finished)]
    pub view: ViewArg,
    /// Physical size of the Design's longest side, or WxH to fit inside [default: the Document's size]
    #[arg(long, value_parser = parse_size, value_name = "L[unit]|WxH[unit]", conflicts_with = "cell")]
    pub size: Option<SizeSpec>,
    /// Cell pitch in mm (instead of --size)
    #[arg(long, value_parser = parse_positive_mm, value_name = "MM")]
    pub cell: Option<f64>,
    /// With --size or --cell, the Style length kept in mm: gap (the ribbon scales), width (the gap scales), cells (both scale), none [default: none, the Document's units as stored]
    #[arg(long, value_enum, value_name = "WHAT")]
    pub keep: Option<KeepArg>,
    /// Under-gaps: none (one path per Strand), break, or a length such as 0.8mm (pen plotter: stop the under line that far from the over line); laser: none scores whole Centrelines [default: none; laser: break]
    #[arg(long, value_parser = parse_under_gap, value_name = "none|break|MM")]
    pub under_gap: Option<UnderGapArg>,
    /// Raster resolution for png (and px sizes)
    #[arg(long, default_value_t = 300.0, value_parser = parse_dpi, value_name = "N")]
    pub dpi: f64,
    /// PDF paper: A5, A4, A3, Letter, Legal, Tabloid or WxHmm [default: A4]
    #[arg(long, value_name = "PAPER")]
    pub paper: Option<String>,
    /// PDF printable margin in mm [default: 5]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub margin: Option<f64>,
    /// PDF: tile across several sheets with overlap, crop and registration marks
    #[arg(long)]
    pub tile: bool,
    /// PDF: mirror the design (iron-on transfer)
    #[arg(long)]
    pub mirror: bool,
    /// PDF: omit the 100 mm scale bar
    #[arg(long)]
    pub no_scale_bar: bool,
    /// PDF (print, transfer): V-bit depth beside each Strand, or each Crossing: DEG[,strand|crossing] (60 → d = 0.866 × Width)
    #[arg(long, value_parser = parse_depth, value_name = "DEG[,strand|crossing]")]
    pub depth_annotations: Option<DepthArg>,
    /// PDF (print, transfer): wrap the design around a box of WxDxH mm (front/back × sides × height); the design is the band, 2·(W+D) long
    #[arg(long, value_parser = parse_box, value_name = "WxDxH[mm]")]
    pub box_wrap: Option<BoxArg>,
    /// With --box-wrap: a net (lid with the sides folded out) or four strips with corner marks
    #[arg(long, value_enum, default_value_t = BoxLayoutArg::Net, requires = "box_wrap")]
    pub box_layout: BoxLayoutArg,
    /// With --box-wrap: scale the design so its length is the box's perimeter (the Width scales too)
    #[arg(long, requires = "box_wrap")]
    pub box_fit: bool,
    /// Chart (--purpose chart): what it is worked in [default: cross]
    #[arg(long, value_enum, value_name = "MODE")]
    pub mode: Option<ChartModeArg>,
    /// Chart, knitting: gauge as stitches x rows per 10 cm [default: 22x30]
    #[arg(long, value_parser = parse_pair, value_name = "STxROWS")]
    pub gauge: Option<(f64, f64)>,
    /// Chart, beads: bead diameter x length in mm [default: 1.6x1.3, Delica 11/0]
    #[arg(long, value_parser = parse_pair, value_name = "DxL")]
    pub bead_size: Option<(f64, f64)>,
    /// Chart: stitches per cell, ribbon width and Gap in stitches [default: the Grid's, else 6,2,1]
    #[arg(long, value_parser = parse_stitches, value_name = "CELL,RIBBON,GAP")]
    pub stitches: Option<(u32, u32, u32)>,
    /// Chart, cross stitch: omit the backstitch outlines
    #[arg(long)]
    pub no_backstitch: bool,
    /// Solid: a ring of this size SYS:SIZE (ISO:54, US:7, UK:N½, DE:17.2); resizes a cylinder Source so its strip is the circumference [default: the Source's own diameter]
    #[arg(long, value_parser = parse_ring_size, value_name = "SYS:SIZE")]
    pub ring: Option<RingSizeArg>,
    #[command(flatten)]
    pub solid: SolidFlags,
    #[command(flatten)]
    pub cnc: CncFlags,
    #[command(flatten)]
    pub heightmap: HeightmapFlags,
    #[command(flatten)]
    pub shading: ShadingFlags,
    #[command(flatten)]
    pub art: ArtFlags,
    /// Embed the Document in svg/png output (default on)
    #[arg(long, overrides_with = "no_embed")]
    pub embed: bool,
    /// Do not embed the Document (minimal files)
    #[arg(long, overrides_with = "embed")]
    pub no_embed: bool,
    /// Write the Artifact despite Validation errors
    #[arg(long)]
    pub force: bool,
    /// Treat Validation warnings as errors
    #[arg(long)]
    pub strict: bool,
    /// Also write the Validation report (knot-report JSON) to this file
    #[arg(long, value_name = "PATH")]
    pub report: Option<String>,
    /// Allow binary output (png, pdf, dxf) to a terminal
    #[arg(long)]
    pub force_tty: bool,
}

/// Which Style length a resize keeps in mm (`--keep`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum KeepArg {
    /// The Gap stays in mm; the cell and the ribbon Width scale
    Gap,
    /// The Width stays in mm; the cell and the Gap scale
    Width,
    /// Cell counts and ratios stay; Width and Gap scale with the cell
    Cells,
    /// No rewrite: the Document's Style units as stored
    None,
}

impl KeepArg {
    /// The fab rule (`None` = no rewrite).
    pub const fn fab(self) -> Option<knotwork_fab::batch::Keep> {
        match self {
            KeepArg::Gap => Some(knotwork_fab::batch::Keep::Gap),
            KeepArg::Width => Some(knotwork_fab::batch::Keep::Width),
            KeepArg::Cells => Some(knotwork_fab::batch::Keep::Cells),
            KeepArg::None => None,
        }
    }
}

/// `knotwork batch`.
#[derive(Args, Debug)]
#[command(
    group = clap::ArgGroup::new("run").required(true).args(["sizes", "ring"]),
    after_help = "One output per input × size × profile × format, rendered in parallel and written as\n\
each finishes; the summary lists them in input order. Exit 2 if any output fails validation\n\
(without --force); the passing outputs are still written.\n\
\n\
--sizes: a comma list (76mm,89mm,102mm; 3in,3.5in,4in; 89x60mm) or a range FROM-TO<unit>:STEP\n\
(60-100mm:10). --ring: ISO:50-66:2, US:4-13:0.5, UK:J-Z, DE:15.9-21.0:0.3 (Solid rings from a cylinder\n\
Source: each size resizes the band so its strip is the circumference; 3mf by default).\n\
\n\
--name template tokens: {design} {profile} {purpose} {material} {view} {format} {ext} {size}\n\
{w} {h} {cell} {system} {ring} {seed} {index} {strands} {date}; {index:03} zero-pads.\n\
Defaults: {design}_{size}.{ext}; {design}_{profile}_{size}.{ext} with --profiles;\n\
{design}_{system}{ring}.{ext} with --ring. Names are sanitised (/ \\ : * ? \" < > | become -)."
)]
pub struct BatchArgs {
    /// Inputs: .knot files or SVG/PNG with an embedded Document (also `compact:<CODE>`)
    #[arg(value_name = "IN", required = true)]
    pub inputs: Vec<String>,
    /// Sizes: a comma list (76mm,89mm,102mm) or a range (60-100mm:10)
    #[arg(long, value_parser = parse_sizes, value_name = "LIST|RANGE")]
    pub sizes: Option<SizeList>,
    /// Ring sizes SYS:FROM-TO[:STEP] (ISO, US, UK, DE): Solid rings from a cylinder Source
    #[arg(long, value_parser = parse_ring, value_name = "SYS:FROM-TO[:STEP]")]
    pub ring: Option<RingArg>,
    /// The Style length held in mm across sizes [default: gap with more than one size, else none]
    #[arg(long, value_enum, value_name = "WHAT")]
    pub keep: Option<KeepArg>,
    /// Profiles, a comma list (lightburn,cricut_12x12) [default: none, the Purpose's default]
    #[arg(long, visible_alias = "profile", value_delimiter = ',', value_name = "ID,…")]
    pub profiles: Vec<String>,
    /// Output formats, a comma list [default: svg; 3mf with --ring]
    #[arg(long, visible_alias = "format", value_enum, value_delimiter = ',', value_name = "FMT,…")]
    pub formats: Vec<RenderFormat>,
    /// Output directory (created if missing)
    #[arg(long, value_name = "DIR")]
    pub out_dir: PathBuf,
    /// Filename template (see below) [default: depends on the run]
    #[arg(long, value_name = "TEMPLATE")]
    pub name: Option<String>,
    /// Parallel renders [default: the number of cores]
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..), value_name = "N")]
    pub jobs: Option<u16>,
    /// Purpose [default: implied by the Profile; else screen for svg/png, print for pdf, laser for dxf]
    #[arg(long, value_enum)]
    pub purpose: Option<PurposeArg>,
    /// Material: a bundled id (pet_190, ply_3, …) or a *.material.json file
    #[arg(long, value_name = "ID|FILE")]
    pub material: Option<String>,
    /// Style: a Preset id (`knot.bold`) or a *.style.json file [default: the Document's Style]
    #[arg(long, value_name = "PRESET-ID|FILE")]
    pub style: Option<String>,
    /// View
    #[arg(long, value_enum, default_value_t = ViewArg::Finished)]
    pub view: ViewArg,
    /// Laser kerf in mm [default: the Material's]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub kerf: Option<f64>,
    /// Laser/plotter: path order [default: inner-first for laser cuts, strand for pens]
    #[arg(long, value_enum)]
    pub order: Option<OrderArg>,
    /// Laser/plotter: operation layers to write, a comma list of cut, score, engrave, registration [default: all]
    #[arg(long, value_parser = parse_layers, value_name = "LIST")]
    pub layers: Option<knotwork_fab::LayerSelection>,
    /// Laser: what the engrave layer fills
    #[arg(long, value_enum, default_value_t = EngraveArg::Regions)]
    pub engrave: EngraveArg,
    /// Laser: what the score layer carries
    #[arg(long, value_enum, default_value_t = ScoreArg::Centrelines)]
    pub score: ScoreArg,
    #[command(flatten)]
    pub solid: SolidFlags,
    #[command(flatten)]
    pub cnc: CncFlags,
    #[command(flatten)]
    pub heightmap: HeightmapFlags,
    #[command(flatten)]
    pub shading: ShadingFlags,
    /// Plotter: pen line width in mm
    #[arg(long, default_value_t = 0.35, value_parser = parse_positive_len, value_name = "MM")]
    pub pen_width: f64,
    /// Tool the result is worked with (check K01): a bundled id or a *.tool.json file
    #[arg(long, value_name = "ID|FILE")]
    pub tool: Option<String>,
    /// Stencil: Frame margin in mm [default: 15]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub frame_margin: Option<f64>,
    /// Stencil: pencil offset in mm [default: the Material's calibration, else 0.30 for a 0.5 mm pencil]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub pencil_offset: Option<f64>,
    /// Stencil: registration mark kind
    #[arg(long, value_enum)]
    pub registration: Option<RegistrationArg>,
    /// Under-gaps: none, break, or a length such as 0.8mm (pen plotter) [default: none; laser: break]
    #[arg(long, value_parser = parse_under_gap, value_name = "none|break|MM")]
    pub under_gap: Option<UnderGapArg>,
    /// Raster resolution for png (and px sizes)
    #[arg(long, default_value_t = 300.0, value_parser = parse_dpi, value_name = "N")]
    pub dpi: f64,
    /// PDF paper: A5, A4, A3, Letter, Legal, Tabloid or WxHmm [default: A4]
    #[arg(long, value_name = "PAPER")]
    pub paper: Option<String>,
    /// PDF printable margin in mm [default: 5]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub margin: Option<f64>,
    /// PDF: mirror the design (iron-on transfer)
    #[arg(long)]
    pub mirror: bool,
    /// PDF: omit the 100 mm scale bar
    #[arg(long)]
    pub no_scale_bar: bool,
    /// Do not embed the Document in svg/png output
    #[arg(long)]
    pub no_embed: bool,
    /// Write every output despite Validation errors
    #[arg(long)]
    pub force: bool,
    /// Treat Validation warnings as errors
    #[arg(long)]
    pub strict: bool,
}

/// Output file types of `nest`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum NestFormat {
    /// Fabrication SVG in mm, the page = the sheet (default)
    Svg,
    /// DXF per the Profile (R13 flat or 2000 layered)
    Dxf,
    /// PNG preview of the sheet at --dpi
    Png,
}

impl NestFormat {
    /// Name as typed (and the file extension).
    pub const fn name(self) -> &'static str {
        match self {
            NestFormat::Svg => "svg",
            NestFormat::Dxf => "dxf",
            NestFormat::Png => "png",
        }
    }
}

/// How `nest` packs (`--strategy`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum NestStrategyArg {
    /// Skyline bottom-left: largest first, each where its top edge is lowest (denser)
    BottomLeft,
    /// First-fit decreasing-height shelves (rows)
    Shelf,
}

/// `knotwork nest`.
#[derive(Args, Debug)]
#[command(
    after_help = "Every input is rendered for the Purpose its Profile implies (laser, or plotter for cutting-plotter\n\
Profiles; default generic_laser), validated, and placed by its bounding box — turned 90° when that\n\
packs better (--no-rotate keeps parts upright) — on as many sheets as it takes. One file per sheet:\n\
OUT, or OUT_s01, OUT_s02, … when there are several. Parts keep --spacing between them (at least\n\
twice the kerf) and --margin from the sheet edges. Exit 2 when a part fits no sheet or fails\n\
validation (without --force)."
)]
pub struct NestArgs {
    /// Inputs: .knot files or SVG/PNG with an embedded Document (also `compact:<CODE>`)
    #[arg(value_name = "IN", required = true)]
    pub inputs: Vec<String>,
    /// Output path; several sheets are written as OUT_s01, OUT_s02, … [default: stdout, one sheet only]
    #[arg(short, long, value_name = "OUT")]
    pub output: Option<String>,
    /// Output format [default: from the output extension, else svg]
    #[arg(long, value_enum)]
    pub format: Option<NestFormat>,
    /// Sheet: a bed id (glowforge_perf, generic_12x20, cricut_12x12, …) or WxH (600x400mm, 24x12in) [default: the Profile's bed]
    #[arg(long, value_name = "ID|WxH")]
    pub bed: Option<String>,
    /// Copies of every input
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=1000), value_name = "N")]
    pub copies: u32,
    /// Clear distance between parts in mm [default: 2, at least twice the kerf]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub spacing: Option<f64>,
    /// Clear distance from the sheet edges in mm
    #[arg(long, default_value_t = 5.0, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub margin: f64,
    /// Packing strategy
    #[arg(long, value_enum, default_value_t = NestStrategyArg::BottomLeft)]
    pub strategy: NestStrategyArg,
    /// Keep every part upright (no 90° turns)
    #[arg(long)]
    pub no_rotate: bool,
    /// Profile: a bundled id (lightburn, glowforge, cricut_12x12, …) or a *.profile.json file [default: generic_laser]
    #[arg(long, value_name = "ID|FILE")]
    pub profile: Option<String>,
    /// Material: a bundled id (ply_3, pet_190, …) or a *.material.json file
    #[arg(long, value_name = "ID|FILE")]
    pub material: Option<String>,
    /// Physical size of every Design's longest side, or WxH to fit inside [default: each Document's size]
    #[arg(long, value_parser = parse_size, value_name = "L[unit]|WxH[unit]")]
    pub size: Option<SizeSpec>,
    /// With --size, the Style length kept in mm (gap, width, cells, none) [default: none]
    #[arg(long, value_enum, value_name = "WHAT")]
    pub keep: Option<KeepArg>,
    /// Laser kerf in mm [default: the Material's]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub kerf: Option<f64>,
    /// Laser: what the engrave layer fills
    #[arg(long, value_enum, default_value_t = EngraveArg::Regions)]
    pub engrave: EngraveArg,
    /// Laser: what the score layer carries
    #[arg(long, value_enum, default_value_t = ScoreArg::Centrelines)]
    pub score: ScoreArg,
    #[command(flatten)]
    pub shading: ShadingFlags,
    /// Raster resolution of png output
    #[arg(long, default_value_t = 150.0, value_parser = parse_dpi, value_name = "N")]
    pub dpi: f64,
    /// Write the sheets despite Validation errors and parts that do not fit
    #[arg(long)]
    pub force: bool,
    /// Allow binary output (png, dxf) to a terminal
    #[arg(long)]
    pub force_tty: bool,
}

/// `knotwork watch`.
#[derive(Args, Debug)]
#[command(after_help = "Re-renders whenever the input file is saved (200 ms debounce). Errors are printed and\n\
watching continues; stop with Ctrl-C. With --json, stdout carries one NDJSON event per run:\n\
{\"event\":\"rendered\",\"run\":1,\"output\":\"d.svg\",\"ok\":true,\"exit\":0,\"ms\":41}.")]
pub struct WatchArgs {
    /// Every `knotwork render` flag
    #[command(flatten)]
    pub render: RenderArgs,
    /// Render once and exit with the render's exit code
    #[arg(long)]
    pub once: bool,
    /// Clear the terminal before every run
    #[arg(long)]
    pub clear: bool,
}

/// `--sizes`: the parsed items, each with its spelling.
#[derive(Clone, Debug, PartialEq)]
pub struct SizeList(pub Vec<SizeItem>);

/// `--ring`: a parsed ring run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingArg(pub knotwork_fab::RingRunSpec);

/// `knotwork check`.
#[derive(Args, Debug)]
#[command(
    after_help = "A Profile implies its Purpose (lightburn → laser; cricut_*, silhouette_* → stencil, or plotter\n\
with --purpose plotter; carbide_create, vcarve, easel → cnc). Without flags the Document's own\n\
fabrication settings are used, else the screen Purpose.\n\
Exit 0 when the report has no errors (and no warnings with --strict), 2 otherwise."
)]
pub struct CheckArgs {
    /// Input: .knot, SVG/PNG with an embedded Document, `-` or `compact:<CODE>`
    #[arg(value_name = "IN")]
    pub input: String,
    /// Purpose [default: implied by --profile, else the Document's, else screen]
    #[arg(long, value_enum)]
    pub purpose: Option<PurposeArg>,
    /// Profile: a bundled id (lightburn, cricut_12x12, …) or a *.profile.json file
    #[arg(long, value_name = "ID|FILE")]
    pub profile: Option<String>,
    /// Material: a bundled id (pet_190, ply_3, …) or a *.material.json file
    #[arg(long, value_name = "ID|FILE")]
    pub material: Option<String>,
    /// Style: a Preset id or a *.style.json file [default: the Document's Style]
    #[arg(long, value_name = "PRESET-ID|FILE")]
    pub style: Option<String>,
    /// Physical size of the Design's longest side, or WxH to fit inside [default: the Document's size]
    #[arg(long, value_parser = parse_size, value_name = "L[unit]|WxH[unit]", conflicts_with = "cell")]
    pub size: Option<SizeSpec>,
    /// Cell pitch in mm (instead of --size)
    #[arg(long, value_parser = parse_positive_mm, value_name = "MM")]
    pub cell: Option<f64>,
    /// Laser kerf in mm [default: the Material's]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub kerf: Option<f64>,
    /// Cut stencil Frame margin in mm
    #[arg(long, default_value_t = 15.0, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub frame_margin: f64,
    /// Cut stencil pencil offset in mm [default: the Material's calibration, else 0.30 for a 0.5 mm pencil]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub pencil_offset: Option<f64>,
    /// Laser: the cut is a through-cut stencil (Frame, island check)
    #[arg(long)]
    pub stencil: bool,
    /// Solid: a ring of this size SYS:SIZE (ISO:54, US:7, UK:N½, DE:17.2) [default: the Document's, else the Source's own diameter]
    #[arg(long, value_parser = parse_ring_size, value_name = "SYS:SIZE")]
    pub ring: Option<RingSizeArg>,
    #[command(flatten)]
    pub solid: SolidFlags,
    #[command(flatten)]
    pub cnc: CncFlags,
    /// Tool the result is worked with: a bundled id (swivel_knife, v_tool_60_6, …) or a *.tool.json file (check K01)
    #[arg(long, value_name = "ID|FILE")]
    pub tool: Option<String>,
    /// Treat warnings as errors (exit 2)
    #[arg(long)]
    pub strict: bool,
    /// Exit 0 despite errors (the report says `forced`)
    #[arg(long)]
    pub force: bool,
    /// Also write the report (knot-report JSON) to this file
    #[arg(long, value_name = "PATH")]
    pub report: Option<String>,
}

/// Document output file types of `convert`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ConvertFormat {
    /// .knot Document JSON
    Knot,
    /// Same Document JSON
    Json,
    /// TikZ `celtic` picture (Grid Designs)
    Tex,
}

/// `knotwork convert`.
#[derive(Args, Debug)]
pub struct ConvertArgs {
    /// Input: .knot (any supported format_version), SVG/PNG with an embedded Document, `-` or `compact:<CODE>`
    #[arg(value_name = "IN")]
    pub input: String,
    /// Output path or `-`
    #[arg(value_name = "OUT")]
    pub output: String,
    /// Output format [default: from the output extension, else knot]
    #[arg(long, value_enum)]
    pub format: Option<ConvertFormat>,
    /// Indented, diff-friendly layout (default)
    #[arg(long, conflicts_with = "compact")]
    pub pretty: bool,
    /// Canonical single-line layout
    #[arg(long)]
    pub compact: bool,
}

/// Random symmetry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum SymmetryArg {
    /// No symmetry
    None,
    /// Mirror left ↔ right
    H,
    /// Mirror top ↔ bottom
    V,
    /// Both mirrors
    Hv,
    /// Half-turn
    Rot2,
    /// Quarter-turn (square grids)
    Rot4,
}

/// Grid border.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum BorderArg {
    /// Strands turn back at the perimeter
    Closed,
    /// Strands run off every side
    Open,
}

/// `knotwork random`.
#[derive(Args, Debug)]
pub struct RandomArgs {
    /// Seed (u64); drawn from OS entropy when absent; always echoed as `seed: N` on stderr
    #[arg(long, value_name = "U64")]
    pub seed: Option<u64>,
    /// Grid size in cells, CxR (e.g. 12x8)
    #[arg(long, value_parser = parse_grid, value_name = "CxR", required_unless_present = "print_seed")]
    pub grid: Option<GridSize>,
    /// Break density, 0..1
    #[arg(long, default_value = "0.30", value_parser = parse_density, value_name = "D")]
    pub density: f32,
    /// Symmetry applied to every Break placement
    #[arg(long, value_enum, default_value_t = SymmetryArg::None)]
    pub symmetry: SymmetryArg,
    /// Join to a single Strand afterwards
    #[arg(long)]
    pub single_strand: bool,
    /// Border
    #[arg(long, value_enum, default_value_t = BorderArg::Closed)]
    pub border: BorderArg,
    /// Rejected configurations: comma list of tails,ladders,donuts,twists,sinks, or none
    #[arg(long, default_value = "tails,ladders,donuts,twists,sinks", value_name = "LIST")]
    pub filter: String,
    /// Print only the seed (on stdout) and exit
    #[arg(long)]
    pub print_seed: bool,
    /// Output path or `-` [default: stdout]
    #[arg(short, long, value_name = "OUT")]
    pub output: Option<String>,
}

/// `knotwork analyze`.
#[derive(Args, Debug)]
pub struct AnalyzeArgs {
    /// Input: .knot, SVG/PNG with an embedded Document, `-` or `compact:<CODE>`
    #[arg(value_name = "IN")]
    pub input: String,
    /// List every Strand (always present in --json)
    #[arg(long)]
    pub strands: bool,
    /// Print the PD code of a closed Knot instead of the report (adds `pd_code` to --json)
    #[arg(long)]
    pub pd_code: bool,
    /// PD code text: KnotTheory`, SnapPy list, SageMath snippet or the bare list
    #[arg(long, value_enum, default_value_t = PdDialectArg::Knottheory, requires = "pd_code")]
    pub dialect: PdDialectArg,
    /// Classify the symmetry: a Grid's dihedral class with each element's effect on the weave (exact or turned over), or a Border Unit's frieze group (adds `symmetry` to --json)
    #[arg(long)]
    pub symmetry: bool,
}

/// `knotwork analyze --dialect`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum PdDialectArg {
    /// `PD[X[1,5,2,4],…]` with `(* … *)` comments (Mathematica KnotTheory`)
    Knottheory,
    /// `[[1,5,2,4],…]` with `# …` comments (SnapPy `snappy.Link(…)`)
    Snappy,
    /// `L = Link([[…]]); print(L.jones_polynomial()); …` (SageMath)
    Sage,
    /// `[[1,5,2,4],…]` only
    Raw,
}

/// `knotwork fit`.
#[derive(Args, Debug)]
pub struct FitArgs {
    /// A Border Document (its Unit, Corner units and cell pitch); omit to fit a bare Unit (--unit)
    #[arg(value_name = "IN")]
    pub input: Option<String>,
    /// Target length (300mm, 30cm, 11.8in)
    #[arg(long, value_name = "LEN")]
    pub length: String,
    /// Nominal Unit length (without IN; with IN: overrides the cell pitch)
    #[arg(long, value_name = "LEN")]
    pub unit: Option<String>,
    /// Cells per Unit (without IN)
    #[arg(long, value_name = "N", default_value_t = 1)]
    pub cells: u32,
    /// Corner units on the path (without IN)
    #[arg(long, value_name = "N", default_value_t = 0)]
    pub corners: u32,
    /// Cells one Corner unit takes along the path (without IN)
    #[arg(long, value_name = "N", default_value_t = 0)]
    pub corner_cells: u32,
    /// How Units fill the length
    #[arg(long, value_enum, default_value_t = FitPolicyArg::Stretch)]
    pub policy: FitPolicyArg,
    /// Largest accepted stretch, percent
    #[arg(long, value_name = "PCT", default_value_t = 5.0)]
    pub tolerance: f64,
    /// A length the knotwork must not cover (a buckle, holes); repeatable
    #[arg(long, value_name = "LEN")]
    pub exclude: Vec<String>,
}

/// `knotwork fit --policy`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum FitPolicyArg {
    /// Stretch or squeeze every Unit within --tolerance
    Stretch,
    /// Keep nominal Units; leave the remainder as a spacer
    Spacer,
    /// Only counts that fill the length exactly
    Exact,
}

/// Published schemas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum SchemaName {
    /// The .knot Document
    Document,
    /// The Validation report
    Report,
    /// A Preset file (see --kind)
    Preset,
    /// A Pattern-pack manifest (pack.json)
    Pack,
    /// A lesson flow (lessons/*.lesson.json)
    Lesson,
    /// An exercise (exercises/*.exercise.json)
    Exercise,
    /// A corpus entry (corpus/*.corpus.json)
    Corpus,
    /// A Zoomorph glyph (heads/*.json)
    Glyph,
}

/// Preset kinds with a schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum PresetSchemaKind {
    /// Style preset
    Style,
    /// Material preset
    Material,
    /// Profile preset
    Profile,
    /// Tool preset
    Tool,
}

/// `knotwork schema`.
#[derive(Args, Debug)]
pub struct SchemaArgs {
    /// Which schema
    #[arg(value_enum, default_value_t = SchemaName::Document)]
    pub name: SchemaName,
    /// Preset kind for `preset`
    #[arg(long, value_enum, default_value_t = PresetSchemaKind::Style)]
    pub kind: PresetSchemaKind,
    /// Output path or `-` [default: stdout]
    #[arg(short, long, value_name = "OUT")]
    pub output: Option<String>,
    /// List the available schemas and their $id
    #[arg(long)]
    pub list: bool,
}

/// `knotwork compact …`.
#[derive(Subcommand, Debug)]
pub enum CompactCmd {
    /// Print the Compact code (or share link) of a Grid Design
    Encode(CompactEncodeArgs),
    /// Rebuild a Grid Design from a Compact code or share link
    Decode(CompactDecodeArgs),
}

/// `knotwork compact encode`.
#[derive(Args, Debug)]
pub struct CompactEncodeArgs {
    /// Input: .knot, SVG/PNG with an embedded Document, `-` or `compact:<CODE>`
    #[arg(value_name = "IN")]
    pub input: String,
    /// Print a share link instead of the bare code
    #[arg(long)]
    pub url: bool,
    /// Base of the share link
    #[arg(long, default_value = knotwork_format::compact::DEFAULT_SHARE_BASE, requires = "url", value_name = "URL")]
    pub base: String,
}

/// `knotwork compact decode`.
#[derive(Args, Debug)]
pub struct CompactDecodeArgs {
    /// A Compact code (K1…), a share link (…#k=K1…) or `-` for stdin
    #[arg(value_name = "CODE|URL|-")]
    pub code: String,
    /// Output path or `-` [default: stdout]
    #[arg(short, long, value_name = "OUT")]
    pub output: Option<String>,
}

/// Preset kinds listed by `presets list`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum PresetKindArg {
    /// Style presets (bundled and user)
    Style,
    /// Paper sizes (bundled)
    Paper,
    /// Purposes and whether this build supports them
    Purpose,
    /// Material presets (bundled and user), with grades and "tested by"
    Material,
    /// Profile presets (bundled and user)
    Profile,
    /// Tool presets (bundled and user): carving tools, swivel knife, pyrography pen
    Tool,
}

/// `knotwork presets …`.
#[derive(Subcommand, Debug)]
pub enum PresetsCmd {
    /// List Presets with their source
    List(PresetsListArgs),
    /// Show one Preset
    Show(PresetsShowArgs),
}

/// `knotwork presets list`.
#[derive(Args, Debug)]
pub struct PresetsListArgs {
    /// Only this kind [default: all]
    #[arg(long, value_enum)]
    pub kind: Option<PresetKindArg>,
}

/// `knotwork presets show`.
#[derive(Args, Debug)]
pub struct PresetsShowArgs {
    /// Preset id (e.g. knot.classic, pet_190, lightburn, a4)
    #[arg(value_name = "ID")]
    pub id: String,
}

/// Import sources.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ImportFrom {
    /// celtic-knot-maker link (`…?cols=…&rows=…&k=…`)
    CkmUrl,
    /// rspencer-style ASCII map
    Ascii,
    /// Knotwork Compact code or share link
    Compact,
    /// Knotwork's own format: .knot, or SVG/PNG with an embedded Document
    Knot,
    /// TikZ `celtic`: a `\CelticDrawPath{…}` snippet or file, or a bare key list
    Tikz,
    /// Font-tile text, one cell per ligature or key (see --keymap)
    Font,
    /// Knotter `.knot` file (XML; Knotter 0.8–0.9.6)
    Knotter,
}

/// Font-tile keymaps for `import --from font`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum KeymapArg {
    /// KNOTS Zoo: 4-letter ligatures (`XOXO`, sides clockwise from the top) or its Private Use cells
    KnotsZoo,
    /// ClanBadge: the key block q w e / a s d / z x c; a space is an empty cell
    Clanbadge,
}

/// `knotwork import`.
#[derive(Args, Debug)]
pub struct ImportArgs {
    /// Source format
    #[arg(long, value_enum)]
    pub from: ImportFrom,
    /// Input path, `-` for stdin, or the URL/code itself
    #[arg(value_name = "IN|-|URL")]
    pub input: String,
    /// Font-tile keymap (with --from font)
    #[arg(long, value_enum, default_value_t = KeymapArg::KnotsZoo)]
    pub keymap: KeymapArg,
    /// Output path or `-` [default: stdout]
    #[arg(short, long, value_name = "OUT")]
    pub output: Option<String>,
}

/// `--depth-annotations DEG[,strand|crossing]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthArg {
    /// V-bit included angle, degrees.
    pub bit_deg: f64,
    /// Per Crossing instead of per Strand.
    pub per_crossing: bool,
}

/// `--box-wrap WxDxH`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxArg {
    /// Front/back length, mm.
    pub w: f64,
    /// Side length, mm.
    pub d: f64,
    /// Height, mm.
    pub h: f64,
}

/// `--mode` of a chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ChartModeArg {
    /// Counted cross stitch on Aida (--material aida_11 … aida_18)
    Cross,
    /// Stranded knitting at --gauge (non-square stitches, background = main colour)
    Knit,
    /// Flat peyote, columns offset by half a bead
    BeadPeyote,
    /// Brick stitch, rows offset by half a bead
    BeadBrick,
    /// Loom weaving, rows and columns aligned
    BeadLoom,
}

fn parse_pair(s: &str) -> Result<(f64, f64), String> {
    let t = s.trim().trim_end_matches("mm");
    let v: Vec<f64> = t
        .split(['x', 'X', '×'])
        .map(|p| p.trim().parse::<f64>())
        .collect::<Result<_, _>>()
        .map_err(|_| format!("{s:?} is not AxB (e.g. 22x30)"))?;
    match v.as_slice() {
        [a, b] if a.is_finite() && b.is_finite() && *a > 0.0 && *b > 0.0 => Ok((*a, *b)),
        _ => Err(format!("{s:?} is not two positive numbers AxB (e.g. 22x30)")),
    }
}

fn parse_stitches(s: &str) -> Result<(u32, u32, u32), String> {
    let v: Vec<u32> = s
        .split(',')
        .map(|p| p.trim().parse::<u32>())
        .collect::<Result<_, _>>()
        .map_err(|_| format!("{s:?} is not CELL,RIBBON,GAP (e.g. 6,2,1)"))?;
    match v.as_slice() {
        [c, r, g] if *r >= 1 && *c >= r + 2 => Ok((*c, *r, *g)),
        _ => Err(format!("{s:?}: need CELL,RIBBON,GAP with RIBBON ≥ 1 and CELL ≥ RIBBON + 2 (e.g. 6,2,1)")),
    }
}

/// `--box-layout`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum BoxLayoutArg {
    /// The box net: the lid with the four sides folded out (fold lines dashed, cut lines solid)
    Net,
    /// Four strips (front, right, back, left) with corner marks
    Strips,
}

fn parse_depth(s: &str) -> Result<DepthArg, String> {
    let (deg, per) = s.split_once(',').map_or((s, None), |(d, p)| (d, Some(p.trim())));
    let bit_deg: f64 =
        deg.trim().trim_end_matches('°').parse().map_err(|_| format!("{s:?}: the angle is not a number"))?;
    if !(bit_deg.is_finite() && bit_deg > 0.0 && bit_deg < 180.0) {
        return Err("the V-bit angle must be in (0, 180) degrees".into());
    }
    let per_crossing = match per {
        None | Some("strand") => false,
        Some("crossing") => true,
        Some(p) => return Err(format!("{p:?} is not strand or crossing")),
    };
    Ok(DepthArg { bit_deg, per_crossing })
}

fn parse_box(s: &str) -> Result<BoxArg, String> {
    let t = s.trim().trim_end_matches("mm");
    let v: Vec<f64> = t
        .split(['x', 'X', '×'])
        .map(|p| p.trim().parse::<f64>())
        .collect::<Result<_, _>>()
        .map_err(|_| format!("{s:?} is not WxDxH in mm (e.g. 120x80x30)"))?;
    match v.as_slice() {
        [w, d, h] if [w, d, h].iter().all(|x| x.is_finite() && **x > 0.0) => Ok(BoxArg { w: *w, d: *d, h: *h }),
        _ => Err(format!("{s:?} is not WxDxH with three positive lengths in mm (e.g. 120x80x30)")),
    }
}

/// Worksheet levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum LevelArg {
    /// Dots only: join the dots, draw the plait, count the strands
    #[value(name = "1")]
    L1,
    /// Dots and diagonals: finish the arches, weave, write gcd(p, q)
    #[value(name = "2")]
    L2,
    /// The plait's construction and half the Breaks: add the rest
    #[value(name = "3")]
    L3,
}

/// Worksheet paper.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum WorksheetPaper {
    /// ISO A4, 210 × 297 mm
    A4,
    /// US Letter, 8.5 × 11 in
    Letter,
}

/// Worksheet languages. Everything but English is a machine-assisted draft
/// awaiting native review (`apps/studio/locales/STATUS.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum LangArg {
    /// English
    En,
    /// Welsh (Cymraeg; draft)
    Cy,
    /// German (Deutsch; draft)
    De,
    /// Spanish (español; draft)
    Es,
    /// French (français; draft)
    Fr,
    /// Hungarian (magyar; draft)
    Hu,
    /// Italian (italiano; draft)
    It,
}

impl LangArg {
    /// The BCP 47 tag, as in the JSON body.
    pub const fn tag(self) -> &'static str {
        match self {
            LangArg::En => "en",
            LangArg::Cy => "cy",
            LangArg::De => "de",
            LangArg::Es => "es",
            LangArg::Fr => "fr",
            LangArg::Hu => "hu",
            LangArg::It => "it",
        }
    }
}

/// `knotwork worksheet`.
#[derive(Args, Debug)]
#[command(
    group = clap::ArgGroup::new("source").required(true).args(["input", "grid"]),
    after_help = "Levels: 1 = dots; 2 = dots and diagonals (--steps up to 3 adds the extended\n\
diagonals); 3 = Bain's steps 1-4 for the plait plus half of the Design's Breaks. The grid is\n\
printed at true pitch and never scaled: a grid that does not fit is refused (exit 2) with the\n\
largest cols × rows at that pitch. Every page has a 10 mm check bar.\n\
\n\
--set prints levels 1-3 (pupil pages first, then their answer keys with --answer-key).\n\
--lang cy,en prints Welsh headers with English underneath (also hu, de, fr, it, es; every\n\
language but English is a machine-assisted draft awaiting native review)."
)]
pub struct WorksheetArgs {
    /// Grid Design whose Breaks level 3 marks: .knot, SVG/PNG with an embedded Document, `-` or `compact:<CODE>`
    #[arg(value_name = "IN")]
    pub input: Option<String>,
    /// A plait of CxR cells instead of a Design (e.g. 5x7)
    #[arg(long, value_parser = parse_grid, value_name = "CxR")]
    pub grid: Option<GridSize>,
    /// Level
    #[arg(long, value_enum, default_value_t = LevelArg::L1)]
    pub level: LevelArg,
    /// Bain steps pre-drawn (1 dots, 2 diagonals, 3 extended, 4 arches), clamped to the level [default: 1, 2, 4]
    #[arg(long, value_parser = clap::value_parser!(u8).range(0..=8), value_name = "N")]
    pub steps: Option<u8>,
    /// Dot pitch (cell size) in mm, 5..=25
    #[arg(long, default_value_t = 10.0, value_parser = parse_positive_mm, value_name = "MM")]
    pub pitch: f64,
    /// Paper
    #[arg(long, value_enum, default_value_t = WorksheetPaper::A4)]
    pub paper: WorksheetPaper,
    /// Turn the page (landscape)
    #[arg(long)]
    pub landscape: bool,
    /// Add an answer-key page (the finished knot, its counts and the answer)
    #[arg(long)]
    pub answer_key: bool,
    /// All three levels in one PDF
    #[arg(long, conflicts_with_all = ["level", "steps"])]
    pub set: bool,
    /// Header languages, primary first (one or two): en, cy, de, es, fr, hu, it, or e.g. cy,en
    #[arg(long, value_enum, value_delimiter = ',', default_value = "en", value_name = "LANG[,LANG]")]
    pub lang: Vec<LangArg>,
    /// Dyslexia preset: distinct b/d/p/q, wider spacing, cream paper, 1.5 line spacing
    #[arg(long)]
    pub dyslexia: bool,
    /// Title instead of the default
    #[arg(long, value_name = "TEXT")]
    pub title: Option<String>,
    /// Leave out the Name, Class and Date lines
    #[arg(long)]
    pub no_fields: bool,
    /// Output path, or `-` for stdout [default: stdout]
    #[arg(short, long, value_name = "OUT")]
    pub output: Option<String>,
    /// Allow binary output to a terminal
    #[arg(long)]
    pub force_tty: bool,
}

fn parse_dpi(s: &str) -> Result<f64, String> {
    let v: f64 = s.parse().map_err(|_| format!("{s:?} is not a number"))?;
    if v.is_finite() && (1.0..=10_000.0).contains(&v) { Ok(v) } else { Err("dpi must be in 1..=10000".into()) }
}

fn parse_density(s: &str) -> Result<f32, String> {
    let v: f32 = s.parse().map_err(|_| format!("{s:?} is not a number"))?;
    if (0.0..=1.0).contains(&v) { Ok(v) } else { Err("density must be in 0..=1".into()) }
}

fn parse_non_negative_mm(s: &str) -> Result<f64, String> {
    let v: f64 = s.trim_end_matches("mm").parse().map_err(|_| format!("{s:?} is not a length in mm"))?;
    if v.is_finite() && v >= 0.0 { Ok(v) } else { Err("must be ≥ 0".into()) }
}

fn parse_positive_len(s: &str) -> Result<f64, String> {
    let v: f64 = s.trim_end_matches("mm").parse().map_err(|_| format!("{s:?} is not a length in mm"))?;
    if v.is_finite() && v > 0.0 { Ok(v) } else { Err("must be > 0".into()) }
}

fn parse_under_gap(s: &str) -> Result<UnderGapArg, String> {
    match s {
        "none" => Ok(UnderGapArg::None),
        "break" => Ok(UnderGapArg::Break),
        _ => {
            let v: f64 = s
                .trim_end_matches("mm")
                .parse()
                .map_err(|_| format!("{s:?} is not none, break or a length in mm (0.8mm)"))?;
            if v.is_finite() && v > 0.0 { Ok(UnderGapArg::Mm(v)) } else { Err("the under-gap must be > 0 mm".into()) }
        }
    }
}

fn parse_layers(s: &str) -> Result<knotwork_fab::LayerSelection, String> {
    knotwork_fab::LayerSelection::parse(s)
        .ok_or_else(|| format!("{s:?} is not a comma list of cut, score, engrave, registration"))
}

/// The cross-section swept along every Strand (`--section`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum SectionArg {
    /// Round wire, ⌀ the Width
    Round,
    /// Half-round, flat face inward, Width wide and half as thick
    HalfRound,
    /// D shape: round with a flat inner face 0.7 × Width wide
    D,
    /// Flat strip, Width × --thickness, square edges
    Rect,
    /// Flat strip with its edges rounded (0.2 mm)
    RoundedRect,
}

impl SectionArg {
    /// The fab section (`thick` = `--thickness`, default 0.8 × Width).
    pub fn fab(self, thick: Option<f64>, width: f64) -> knotwork_fab::CrossSection {
        let t = thick.unwrap_or(0.8 * width);
        match self {
            SectionArg::Round => knotwork_fab::CrossSection::Round,
            SectionArg::HalfRound => knotwork_fab::CrossSection::HalfRound,
            SectionArg::D => knotwork_fab::CrossSection::d(),
            SectionArg::Rect => knotwork_fab::CrossSection::Flat { thick_mm: t },
            SectionArg::RoundedRect => knotwork_fab::CrossSection::RoundedRect { thick_mm: t, r_mm: 0.2 },
        }
    }
}

/// Solid (`--purpose solid`) flags shared by `render`, `batch` and `check`.
#[derive(Args, Debug, Clone, Default)]
pub struct SolidFlags {
    /// Solid: cross-section swept along every Strand [default: round]
    #[arg(long, value_enum)]
    pub section: Option<SectionArg>,
    /// Solid: section thickness in mm for rect and rounded-rect [default: 0.8 × Width]
    #[arg(long, value_parser = parse_positive_len, value_name = "MM")]
    pub thickness: Option<f64>,
    /// Solid: height between an over and an under Pass in mm [default: the section thickness]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub weave_height: Option<f64>,
    /// Solid: a solid band under the knot, this thick in mm (a smooth inside for rings) [default: none, openwork]
    #[arg(long, value_parser = parse_positive_len, value_name = "MM")]
    pub base_band: Option<f64>,
    /// Solid: mesh grid spacing in mm [default: Width / 12]
    #[arg(long, value_parser = parse_positive_len, value_name = "MM")]
    pub mesh_resolution: Option<f64>,
}

/// CNC (`--purpose cnc`) flags shared by `render`, `batch` and `check`.
#[derive(Args, Debug, Clone, Default)]
pub struct CncFlags {
    /// CNC: V-bit angle in degrees (90, 60, 30, …); the report gives the depth w / (2·tan(θ/2)) [default: 90]
    #[arg(long, value_parser = parse_bit, value_name = "DEG")]
    pub bit: Option<f64>,
    /// CNC: stock thickness in mm; N01 warns when a cut leaves less than 1 mm [default: the Material's]
    #[arg(long, value_parser = parse_positive_len, value_name = "MM")]
    pub stock: Option<f64>,
    /// CNC: V-carve centrelines stop this far past the Gap boundary of every under-crossing, in mm [default: half the Width]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub stop: Option<f64>,
    /// CNC: write an inlay pair (INLAY_F pocket, INLAY_M plug mirrored beside it), the plug inset by this glue gap in mm (0.05–0.1)
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub inlay: Option<f64>,
}

impl CncFlags {
    /// True when any flag is given.
    pub fn any(&self) -> bool {
        self.bit.is_some() || self.stock.is_some() || self.stop.is_some() || self.inlay.is_some()
    }

    /// The fab spec.
    pub fn spec(&self) -> knotwork_fab::CncSpec {
        knotwork_fab::CncSpec {
            bit_deg: self.bit.unwrap_or(90.0),
            stock_mm: self.stock,
            stop_mm: self.stop,
            inlay: self.inlay.map(knotwork_fab::InlaySpec::with_gap),
            ..knotwork_fab::CncSpec::default()
        }
    }
}

/// Heightmap grey depth (`--grey-bits`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum GreyBitsArg {
    /// 256 levels
    #[value(name = "8")]
    Eight,
    /// 65,536 levels
    #[value(name = "16")]
    Sixteen,
}

/// Heightmap (`--purpose cnc --format png --heightmap`) flags.
#[derive(Args, Debug, Clone, Default)]
pub struct HeightmapFlags {
    /// CNC, png: write a greyscale relief heightmap (over Passes higher, background black) instead of a preview
    #[arg(long)]
    pub heightmap: bool,
    /// Heightmap resolution in pixels per mm [default: 10]
    #[arg(long, value_parser = parse_positive_len, value_name = "N")]
    pub px_per_mm: Option<f64>,
    /// Heightmap grey depth [default: 16]
    #[arg(long, value_enum, value_name = "BITS")]
    pub grey_bits: Option<GreyBitsArg>,
    /// Heightmap: rounded ribbons (the edge at half the centre height) instead of flat tops
    #[arg(long)]
    pub rounded: bool,
}

impl HeightmapFlags {
    /// True when a heightmap-only flag is given.
    pub fn any(&self) -> bool {
        self.heightmap || self.px_per_mm.is_some() || self.grey_bits.is_some() || self.rounded
    }

    /// The fab spec (`weave_height` from `--weave-height`).
    pub fn spec(&self, weave_height: Option<f64>) -> knotwork_fab::HeightmapSpec {
        let d = knotwork_fab::HeightmapSpec::default();
        knotwork_fab::HeightmapSpec {
            px_per_mm: self.px_per_mm.unwrap_or(d.px_per_mm),
            bit_depth: match self.grey_bits {
                Some(GreyBitsArg::Eight) => knotwork_fab::BitDepth::Eight,
                _ => knotwork_fab::BitDepth::Sixteen,
            },
            weave_height_mm: weave_height,
            profile: if self.rounded {
                knotwork_fab::RibbonProfile::Rounded { edge: 0.5 }
            } else {
                knotwork_fab::RibbonProfile::Flat
            },
            ..d
        }
    }
}

/// Laser engrave shading (`--shading`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ShadingArg {
    /// Filled polygons (the default)
    None,
    /// Parallel lines at --hatch-angle
    Hatch,
    /// Two families of lines, at --hatch-angle and 90° to it
    Crosshatch,
}

/// Laser engrave-shading flags shared by `render`, `batch` and `nest`.
#[derive(Args, Debug, Clone, Default)]
pub struct ShadingFlags {
    /// Laser: engrave the --engrave polygons with hatch or cross-hatch lines (Line mode) instead of fills [default: none]
    #[arg(long, value_enum)]
    pub shading: Option<ShadingArg>,
    /// Laser: hatch line spacing in mm [default: 0.5]
    #[arg(long, value_parser = parse_positive_len, value_name = "MM")]
    pub hatch_spacing: Option<f64>,
    /// Laser: hatch angle in degrees from +x, clockwise on screen [default: 45]
    #[arg(long, value_parser = parse_angle, value_name = "DEG", allow_hyphen_values = true)]
    pub hatch_angle: Option<f64>,
    /// Laser: keep hatch lines this far inside the outlines, in mm [default: 0]
    #[arg(long, value_parser = parse_non_negative_mm, value_name = "MM")]
    pub hatch_inset: Option<f64>,
}

impl ShadingFlags {
    /// True when a hatch flag is given.
    pub fn any(&self) -> bool {
        self.shading.is_some()
            || self.hatch_spacing.is_some()
            || self.hatch_angle.is_some()
            || self.hatch_inset.is_some()
    }

    /// The fab shading (`None` without `--shading` or with `none`).
    pub fn spec(&self) -> Option<knotwork_fab::Shading> {
        let pattern = match self.shading? {
            ShadingArg::None => return None,
            ShadingArg::Hatch => knotwork_fab::HatchPattern::Hatch,
            ShadingArg::Crosshatch => knotwork_fab::HatchPattern::CrossHatch,
        };
        let d = knotwork_fab::Shading::default();
        Some(knotwork_fab::Shading {
            pattern,
            spacing_mm: self.hatch_spacing.unwrap_or(d.spacing_mm),
            angle_deg: self.hatch_angle.unwrap_or(d.angle_deg),
            inset_mm: self.hatch_inset.unwrap_or(d.inset_mm),
        })
    }
}

/// Art and preview flags of `render`: layered output,
/// mock previews, animation and the thermal-transfer preset.
#[derive(Args, Debug, Clone)]
pub struct ArtFlags {
    /// png: write one PNG per layer (OUT-01-background.png, …) instead of the flat image; see also --format psd|zip
    #[arg(long)]
    pub layered: bool,
    /// png: a mock preview of the made piece instead of the drawing
    #[arg(long, value_enum, value_name = "KIND")]
    pub preview: Option<PreviewArg>,
    /// --preview engraved: wood or metal [default: wood]
    #[arg(long, value_enum)]
    pub finish: Option<FinishArg>,
    /// gif/apng: what moves [default: reveal-strand]
    #[arg(long, value_enum)]
    pub anim: Option<AnimArg>,
    /// gif/apng: length of the motion in seconds
    #[arg(long, default_value_t = 4.0, value_parser = parse_positive_len, value_name = "S")]
    pub duration: f64,
    /// gif/apng: nominal frames per second (GIF delays are whole centiseconds)
    #[arg(long, default_value_t = 24, value_parser = clap::value_parser!(u8).range(1..=60), value_name = "N")]
    pub fps: u8,
    /// gif/apng: hold the last frame this long, in seconds
    #[arg(long, default_value_t = 1.0, value_parser = parse_non_negative_mm, value_name = "S")]
    pub hold: f64,
    /// gif/apng: play once instead of looping
    #[arg(long)]
    pub no_loop: bool,
    /// --anim travel: marker length in mm [default: 2 × Width]
    #[arg(long, value_parser = parse_positive_len, value_name = "MM")]
    pub marker: Option<f64>,
    /// Transfer sheet for a thermal stencil printer (Profile thermal_transfer): 1-bit png pieces at --dpi (300 or 203), or pdf
    #[arg(long)]
    pub thermal: bool,
    /// --thermal: the printer's media [default: roll]
    #[arg(long, value_enum)]
    pub thermal_media: Option<ThermalMediaArg>,
    /// --thermal: line weight in mm (at least 0.3 transfers reliably) [default: 0.35]
    #[arg(long, value_parser = parse_positive_len, value_name = "MM")]
    pub line_weight: Option<f64>,
    /// --thermal: do not mirror (the default mirrors, the stencil goes on face down)
    #[arg(long)]
    pub no_mirror: bool,
}

impl Default for ArtFlags {
    fn default() -> Self {
        ArtFlags {
            layered: false,
            preview: None,
            finish: None,
            anim: None,
            duration: 4.0,
            fps: 24,
            hold: 1.0,
            no_loop: false,
            marker: None,
            thermal: false,
            thermal_media: None,
            line_weight: None,
            no_mirror: false,
        }
    }
}

impl ArtFlags {
    /// True when a thermal flag other than --thermal is given.
    pub fn thermal_any(&self) -> bool {
        self.thermal_media.is_some() || self.line_weight.is_some() || self.no_mirror
    }

    /// True when an animation flag is given.
    pub fn anim_any(&self) -> bool {
        self.anim.is_some() || self.marker.is_some() || self.no_loop
    }
}

fn parse_bit(s: &str) -> Result<f64, String> {
    let v: f64 = s.trim_end_matches('°').parse().map_err(|_| format!("{s:?} is not an angle in degrees"))?;
    if v.is_finite() && v > 0.0 && v < 180.0 { Ok(v) } else { Err("a V-bit angle lies between 0 and 180°".into()) }
}

fn parse_angle(s: &str) -> Result<f64, String> {
    let v: f64 = s.trim_end_matches('°').parse().map_err(|_| format!("{s:?} is not an angle in degrees"))?;
    if v.is_finite() { Ok(v) } else { Err("the angle must be finite".into()) }
}

/// `--ring SYS:SIZE`: one ring size (ISO:54, US:7, UK:N½, DE:17.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingSizeArg(pub knotwork_fab::RingSize);

pub(crate) fn parse_ring_size(s: &str) -> Result<RingSizeArg, String> {
    let bad = || format!("{s:?} is not SYS:SIZE (ISO:54, US:7, UK:N, DE:17.2)");
    let (sys, v) = s.split_once(':').ok_or_else(bad)?;
    let system = knotwork_fab::RingSystem::parse(sys).ok_or_else(bad)?;
    let value = system.parse_value(v).ok_or_else(bad)?;
    let d = knotwork_fab::ring_inner_diameter(knotwork_fab::RingSize { system, value });
    if !(d.is_finite() && d > 5.0 && d < 200.0) {
        return Err(format!("{s:?}: inner diameter {d:.2} mm is out of range"));
    }
    Ok(RingSizeArg(knotwork_fab::RingSize { system, value }))
}

/// `knotwork pack …`.
#[derive(Subcommand, Debug)]
pub enum PackCmd {
    /// Start a new pack folder: pack.json, README.md, LICENSE (CC0-1.0 unless --licence) and the conventional folders
    New(PackNewArgs),
    /// Read a pack and report every issue (exit 2 when there are errors)
    Validate(PackDirArgs),
    /// List a pack folder's items (Templates, Presets, lessons, exercises, corpus), or the installed packs without DIR
    List(PackListArgs),
    /// Regenerate thumbs/*.svg for every Template and corpus design
    Thumbs(PackThumbsArgs),
    /// Validate a pack folder, seal it (content_sha256) and zip it into one .knotpack file to share
    Build(PackBuildArgs),
    /// Show a .knotpack or pack folder: manifest, counts, content hash and integrity, licence, compatibility
    Info(PackInfoArgs),
    /// Install a .knotpack (or a pack folder) into the user packs folder, reporting what it shadows
    Install(PackInstallArgs),
    /// Remove an installed pack by id
    Uninstall(PackUninstallArgs),
}

/// Where installed packs live.
#[derive(Args, Debug, Clone)]
pub struct PacksDirArg {
    /// Installed-packs folder [default: <presets-dir>/packs, where render --style/--material/--profile look]
    #[arg(long, value_name = "DIR")]
    pub packs_dir: Option<PathBuf>,
}

/// `knotwork pack new`.
#[derive(Args, Debug)]
pub struct PackNewArgs {
    /// The folder to create (must not exist or be empty)
    #[arg(value_name = "DIR")]
    pub dir: PathBuf,
    /// Pack id, `vendor.name` (lowercase a-z 0-9 _ -; knot.* is reserved)
    #[arg(long, value_name = "ID")]
    pub id: String,
    /// Display name [default: from the id]
    #[arg(long, value_name = "NAME")]
    pub name: Option<String>,
    /// Licence as an SPDX expression
    #[arg(long, value_name = "SPDX", default_value = "CC0-1.0")]
    pub licence: String,
    /// Author (written only when given)
    #[arg(long, value_name = "NAME")]
    pub author: Option<String>,
}

/// `knotwork pack list`.
#[derive(Args, Debug)]
pub struct PackListArgs {
    /// The pack folder (the one holding pack.json); without it, the installed packs
    #[arg(value_name = "DIR")]
    pub dir: Option<PathBuf>,
    #[command(flatten)]
    pub packs: PacksDirArg,
}

/// `knotwork pack build`.
#[derive(Args, Debug)]
pub struct PackBuildArgs {
    /// The pack folder (the one holding pack.json)
    #[arg(value_name = "DIR")]
    pub dir: PathBuf,
    /// Output file [default: <id>-<version>.knotpack in the current folder]
    #[arg(short, long, value_name = "OUT")]
    pub output: Option<PathBuf>,
}

/// `knotwork pack info`.
#[derive(Args, Debug)]
pub struct PackInfoArgs {
    /// A .knotpack file or a pack folder
    #[arg(value_name = "PACK")]
    pub pack: PathBuf,
}

/// `knotwork pack install`.
#[derive(Args, Debug)]
pub struct PackInstallArgs {
    /// A .knotpack file or a pack folder
    #[arg(value_name = "PACK")]
    pub pack: PathBuf,
    #[command(flatten)]
    pub packs: PacksDirArg,
    /// Install even when the files do not match the pack's content_sha256 (edited after it was built)
    #[arg(long)]
    pub force: bool,
}

/// `knotwork pack uninstall`.
#[derive(Args, Debug)]
pub struct PackUninstallArgs {
    /// The pack id (see `knotwork pack list`)
    #[arg(value_name = "ID")]
    pub id: String,
    #[command(flatten)]
    pub packs: PacksDirArg,
}

/// `knotwork pack validate|list`.
#[derive(Args, Debug)]
pub struct PackDirArgs {
    /// The pack folder (the one holding pack.json)
    #[arg(value_name = "DIR")]
    pub dir: PathBuf,
}

/// `knotwork pack thumbs`.
#[derive(Args, Debug)]
pub struct PackThumbsArgs {
    /// The pack folder (the one holding pack.json)
    #[arg(value_name = "DIR")]
    pub dir: PathBuf,
    /// Write the thumbnails under this folder instead of DIR
    #[arg(short, long, value_name = "OUT")]
    pub output: Option<PathBuf>,
}

/// `knotwork glyphs`.
#[derive(Subcommand, Debug)]
pub enum GlyphsCmd {
    /// List every glyph: id, kind, title and where it comes from
    List,
    /// Preview a glyph as SVG (neck one Width of 10 mm, port marked), or write its glyph file (.json)
    Show(GlyphShowArgs),
}

/// `knotwork glyphs show`.
#[derive(Args, Debug)]
pub struct GlyphShowArgs {
    /// Glyph id or reference (`knot.heads.hound`, `acme.heads.wolf;mirror`)
    #[arg(value_name = "ID")]
    pub id: String,
    /// Output: an .svg preview or a .json glyph file (a heads/*.json template) [default: SVG on stdout]
    #[arg(short, long, value_name = "PATH")]
    pub output: Option<String>,
}

/// Interior arrangement of `knotwork fill`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum LatticeArg {
    /// Square points merged into quadrilaterals (the plait look)
    Square,
    /// Triangular points kept as triangles (three-way weave)
    Hex,
}

/// `knotwork fill`.
#[derive(Args, Debug)]
pub struct FillArgs {
    /// The outline: an SVG file (first path, polygon, rect, circle or ellipse; user units as mm unless width/viewBox say otherwise) or a JSON list of [x, y] points in mm
    #[arg(long, value_name = "FILE")]
    pub outline: PathBuf,
    /// Lattice pitch: one cell of the fill
    #[arg(long, value_parser = parse_positive_mm, default_value = "10mm", value_name = "MM")]
    pub spacing: f64,
    /// Interior arrangement
    #[arg(long, value_enum, default_value_t = LatticeArg::Square)]
    pub lattice: LatticeArg,
    /// Output .knot [default: stdout]
    #[arg(short, long, value_name = "PATH")]
    pub output: Option<String>,
}
