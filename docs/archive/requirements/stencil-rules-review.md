# Stencil rules review — owner's claims vs primary sources

Status: RESEARCH (v0.1), fetched 2026-10-24. Companion to `research-fabrication-export.md` (§1–3, §11–12), whose Ponoko / Cricut-import / Silhouette-import / LightBurn findings are **not repeated** here, only referenced as "[prior §n]".

Verdict scale: **VERIFIED** (primary source agrees; cited) · **SUPPORTED** (credible manufacturer/vendor/industry source agrees) · **CONVENTION** (widely practised, no authoritative source found) · **UNVERIFIED** (nothing found) · **CONTRADICTED** (source gives different numbers — stated). Quotes are ≤ 40 words. Anything not fetched this session is marked **[unverified]**; no numbers are invented.

---

## §0 Summary verdicts

| # | Owner's claim (abridged) | Verdict | One-line reason |
|---|---|---|---|
| C1 | Repeat-use stencils are best plotter/laser-cut from vector; hand cutting works but slower | **SUPPORTED** | Cricut, Silhouette and Stencil Ease all sell/document machine-cut reusable stencil film; "slower" is unquantified |
| C2a | PET/Mylar 0.18–0.25 mm, transparent, stable, lasts years | **SUPPORTED, range CONTRADICTED** | Suppliers sell 0.10–0.36 mm; 0.25 mm (10 mil) is the "most commonly used" indoor grade; 0.10–0.19 mm is what plotters cut easiest. "Years" unverified; Grafix limits outdoor life to < 1 year |
| C2b | PP folder plastic: cheap, soft, bridges tear | **UNVERIFIED** | No stencil supplier lists PP; the polyolefins actually sold are 1–3 mm LDPE/LLDPE for spray work |
| C2c | 3 mm plywood/acrylic — laser only | **SUPPORTED** | Cricut: acrylic "cannot cut"; Knife Blade ≤ 2.4 mm; Silhouette blade exposure ≤ 3 mm, balsa ≤ 1.5 mm → plotters excluded by vendor docs |
| C3 | Four methods: plotter / laser / hot knife on glass / scalpel over spray-glued print | **VERIFIED (1,2), SUPPORTED (3,4)** | Plotter: vendor docs. Laser: Ponoko [prior §2.4] + Grafix. Hot knife: Grafix + Versa-Tool spec. Knife: Stencil Ease kit. "Smoother than scalpel", "hours" = CONVENTION |
| C4a | Convert stroke → closed outline | **SUPPORTED** | Cricut imports "all vectors … as cut lines"; Glowforge "strokes become cuts" [prior §1.1, §2.2] — a stroked centreline would cut one line, not a ribbon |
| C4b | Over/under gaps become bridges holding islands | **VERIFIED** | Silhouette: islands "must be connected by a space (bridge) to the outside of the design" |
| C4c | Bridges ≥ 1.5–2 mm in film | **CONVENTION / partly CONTRADICTED** | Ponoko laser-PETG: ≥ 1 mm [prior §3]; Cricut Knife Blade (thick stock): cuts ≥ pencil diameter, pieces ≥ 19 mm. No source gives 1.5–2 mm for film |
| C4d | Enlarge pattern rather than thin bridges | **SUPPORTED (principle)** | Cricut: pieces < ¾ in "may separate or fall apart"; Silhouette: minimum size depends on machine, intricacy, material |
| C5 | Inset cut by ≈ 0.25 mm for a 0.5 mm pencil | **CONTRADICTED (number), CONVENTION (method)** | JIS: a "0.5 mm" lead is actually 0.55–0.58 mm → radius 0.275–0.29 mm before tilt. Nothing published on pencil-traced stencils |
| C6 | Holes/crosses at both ends for repeating borders | **CONVENTION** | Annie Sloan's repeat tutorial aligns by eye; Stencil Ease sells interlocking/multi-overlay sets; no geometry published |
| C7 | Cheapest good result: Mylar + hot knife; plotter pays off after a few jobs | **UNVERIFIED** | Economic opinion; no price comparison fetched |

---

## §1 Per-claim review

### C1 — Machine-cut from vector is the right default for reuse

**SUPPORTED.** Stencil Ease (US stencil manufacturer) describes its own product as "Durable Materials | Precision Laser Cut" and says of film: "Mylar is the best material for reusable stencils for Cricut and other similar machines … Vinyl is cheap but it can stretch and tear and can only be used one[ce]." Cricut documents a "Flexible Stencil Film" workflow on every current machine and Silhouette documents reusable "Stencil Material (Rolled)" up to 12 × 24 in and "Stencil Sheets" up to 8.5 × 11 in. Why machine-cut helps repeatability is stated by Stencil Ease: Mylar "does not stretch, so it can replicate images accurately and repeatedly."

Hand cutting is clearly a live option — Stencil Ease sells a 360°-head swivel knife (Gyro-Cut) with "Self-Healing Cutting Mats, Repositionable Spray Adhesive, and 4 mil blank Mylar sheets" as the kit. **No source quantifies that it is slower**; treat the time claim as CONVENTION.

### C2 — Materials

**C2a Mylar/PET film.** Grafix (maker of Dura-Lar polyester film) lists the properties the owner relies on: "Will not tear, absorb moisture or discolor with age · Heat resistant · Dimensionally stable · Lays flat". Grafix also confirms "Mylar refers to polyester film, which Grafix offers under the trade name Dura-Lar®." Thickness, however, is sold across a wider range than the owner states:

| Supplier gauge | mm (supplier table) | mm (computed 25.4 µm/mil) | Supplier's positioning |
|---|---|---|---|
| 4 mil | 0.10 | 0.102 | "easiest to cut and is great value" (Stencil Ease); "sheet of copier paper" (Grafix) |
| 5 mil | 0.127 (Grafix) | 0.127 | adhesive-backed grade; Matte Dura-Lar drawing film |
| 6 mil | 0.16 | 0.152 | "still cuttable by all machines … more durable … Better for smaller features" |
| 7 / 7.5 mil | 0.18 / 0.19 | 0.178 / 0.191 | "the most durable … We recommend this for the Cricut maker"; "Light Duty … slightly less durable" than 10 mil |
| 10 mil | 0.26 | 0.254 | "our most commonly used stencil material for indoor uses"; "super fine detail like our cookie stencils" |
| 14 mil | 0.36 | 0.356 | "Medium-Duty … not recommended for fine decorative applications when paint is being rolled on"; "flat surfaces" only |

(Stencil Ease's own mm column has rounding/typo errors — it lists 60 mil and 125 mil both as 1.54 mm; use the computed column.)

So the owner's 0.18–0.25 mm band is the *durable-reuse* band (7.5–10 mil), which is right for the stated goal; but the *plotter-friendliest* band is 0.10–0.19 mm, and 0.36 mm exists for heavy roller work. The product should expose both. "Lasts years" is **unverified**; Grafix only says Dura-Lar suits outdoor use "in the short term (less than 1 year)".

Transparency: Clear Dura-Lar is transparent; Stencil Ease Mylar is sold as stencil film (translucency not stated). Fine for alignment either way.

**C2b PP sheet.** **UNVERIFIED.** No supplier fetched sells polypropylene as stencil stock. The polyolefins that *are* sold for stencils are much thicker: Stencil Ease 40 mil (1.02 mm) LDPE "great for laser cutting small alphabet stencils … with lots of detail", and 1/16 in and 1/8 in LLDPE for "spray painting equipment, parking lots, athletic fields", where "paint rollers, brushes and stencil brushes are more difficult to use with this thicker material and are not recommended". The owner's observation that thin PP bridges tear is plausible (PP is softer than PET) but rests on no source; keep PP as a user preset flagged "owner-tested".

**C2c 3 mm plywood / acrylic — laser only.** **SUPPORTED by exclusion.** Cricut Maker: "Knife Blade cuts through dense materials up to 3/32 in (2.4mm) thick"; its wood list is balsa 1/32–3/32 in and basswood 1/32–1/16 in only; and "Cricut Maker series machines can Engrave on hard acrylic with the Engraving Tip, but cannot cut it." Silhouette: roller clearance "3 mm – Cameo 4 series, Cameo 5 series", blade exposure "3 mm – 3mm Kraft Blade" at most, and for wood "some semi-soft balsa wood sheets that are at 1.5 mm or less". Neither vendor lists plywood or acrylic as cuttable. Laser handles both (Ponoko kerf/feature data [prior §2.4]).

### C3 — Cutting methods

1. **Cutting plotter from SVG — VERIFIED.** Cricut's material matrix cuts "Mylar" and "Flexible Stencil Film" with the Fine-Point Blade and has a setting literally named "Stencil Film – 0.4 mm" (Fine-Point Blade), so 0.1–0.4 mm films are inside the standard blade's envelope. Silhouette's standard blades expose "a maximum of 1 mm". Cricut's stencil workflow: "Use a weeder to remove negatives, leaving the stencil on the liner." SVG/DXF intake rules are in [prior §1].
2. **Laser — VERIFIED for film, SUPPORTED as the only route for 3 mm rigid stock.** Grafix: "Grafix recommends Dura-Lar or Drafting Film if using a laser or heating tool to cut stencils. Cut these films one sheet at a time or they will melt together." Safety point the owner's notes lack: Grafix's Clear-Lay is "a vinyl based film" and they say "DO NOT cut this film with a laser or heating tool" — PVC must never be lasered. Grafix also confirms adhesive-backed Dura-Lar "can be laser cut in single sheets and in stacks."
3. **Hot knife on glass — SUPPORTED as a method; "best manual method" and "smoother than scalpel" are CONVENTION.** Grafix explicitly pairs Dura-Lar with a "heating tool" for stencils (above). The Walnut Hollow Creative Versa-Tool is specified (Blick listing) as heating "to 950°F (510°C) for hot knife cutting, woodburning … stencil cutting". No source compares curve quality against a scalpel. Grafix's "one sheet at a time or they will melt together" applies.
4. **Scalpel/swivel knife over a spray-glued print — SUPPORTED.** Stencil Ease's recommended manual kit is exactly this: swivel cutter + "Self-Healing Cutting Mats, Repositionable Spray Adhesive, and 4 mil blank Mylar sheets". Grafix lists "3M 77 spray adhesive" among adhesives compatible with its film, and says of knife work: "Clear-Lay works best if using a craft knife or blade to cut". "A complex knot takes hours" — CONVENTION.

### C4 — File preparation and bridges

**C4a Stroke → outline: SUPPORTED.** Cutters treat every path as a cut line, so a ribbon drawn as a stroked centreline would produce one slit, not two edges: Cricut "all vectors are imported as cut lines"; Glowforge "strokes become cuts and fills become engraves" [prior §1.1, §2.2]. Inkscape's *Stroke to Path* is one way; the product should emit closed outlines natively (filled compound path, even-odd) so the user never needs the step.

**C4b Islands held by bridges: VERIFIED.** Silhouette, on its reusable stencil media: "inner parts of designs (islands) must be connected by a space (bridge) to the outside of the design." Cricut makes the same point from the other direction: Stencil Film islands "such as the inside of letters like O" need Transfer Tape because they are *not* bridged — i.e. unbridged islands only work for single-placement adhesive film, never for a reusable traced stencil. For a knot, the over/under gaps are the natural bridges only when gap ≥ min_bridge.

**C4c Bridge ≥ 1.5–2 mm: CONVENTION, and the only published numbers differ.** Ponoko (laser, PETG): "Typically the smallest you want to go is 1 mm" [prior §3]. Cricut, for Knife Blade in thick stock: "Width of cuts should not be smaller than the diameter of a pencil … shapes no smaller than ¾ in (1.9 cm)" — i.e. ≈ 7 mm webs and ≥ 19 mm pieces in 1.5–2.4 mm material. Silhouette declines to give a number: "How Small Can I Cut? … dependent on … The Machine you have … Design Intricacy … Material Type". Stencil Ease implies bridge strength scales with gauge ("6 mil … Better for smaller features"; 10 mil for "super fine detail"). Conclusion: 1.5 mm for plotter-cut film is a sensible, untested default; 1 mm is the laser floor; it must be exposed as a per-material parameter with a tear-test note (§5).

**C4d Enlarge, don't thin: SUPPORTED as principle.** Cricut: "thin lines or pieces smaller than ¾ in (1.9 cm) may separate or fall apart during cutting." Nobody states "scale the pattern"; the product can implement it as a computed minimum scale (§3.2).

### C5 — Pencil offset

**Method = CONVENTION (pure geometry); number = CONTRADICTED.** Wikipedia (citing JIS): "The Japanese JIS standard for mechanical pencil leads, states that the actual diameter for '0.5 mm' lead … should range from 0.55 mm to 0.58 mm." So the lead radius is 0.275–0.29 mm, not 0.25. Two further effects, both unquantified in any source fetched: (a) a tilted pencil puts the graphite contact point outside the lead's axis → the traced line centre is further out than r; (b) a worn lead marks a band ≈ lead-diameter wide, so the ribbon's *visible* edge depends on whether the user reads the inner or outer edge of the graphite. Default 0.30 mm for a 0.5 mm pencil (upper JIS bound) is the defensible starting value; the owner's "always use the same pencil" is good practice and should become a *calibration* step (§5). No stencil vendor fetched discusses pencil tracing at all — their stencils are for paint.

### C6 — Registration for repeats

**CONVENTION.** Annie Sloan's repeat-pattern guide aligns a tile stencil by eye ("don't worry about lining it up too precisely") and only adds: "give your stencil a coat of water-based varnish. This will make the stencil more rigid"; "Place your stencil down on the surface one motif apart … prevents the first tile motif from being smudged." Stencil Ease sells "Interlocking Letter & Number Stencil Sets" (Quadra-Lock) and multi-overlay stencils, which are registration *products*, but publishes no mark geometry. Hole/cross marks at both ends are standard shop practice and physically sound; adopt them as defaults with "convention" labels (§3.3).

### C7 — Economics

**UNVERIFIED.** No pricing fetched for hot-knife tools vs plotters; Stencil Ease's cheapest stock is 4 mil Mylar, consistent with "Mylar is cheap", but that is all. Leave out of the product's rule set; keep as a help-text opinion attributed to the owner.

---

## §2 Standards and frameworks found

### 2.1 IPC-7525 (solder-paste stencils) — numbers **[unverified]**
The IPC shop page and the PDF table of contents returned no readable text; no web/bridge values were obtained, so none are reported. What *was* fetched: Beta LAYOUT manufactures stainless SMD stencils with "Material thicknesses 75 µm to 200 µm" (pool) and "50 µm to 300 µm" (custom), laser-cut. That is the same thickness regime as 4–10 mil Mylar, but steel at ~200 GPa vs PET at ~3–4 GPa makes IPC web rules non-transferable to craft film even if obtained; IPC's aperture rules (area/aspect ratio) concern paste release, not tear strength. **Do not borrow IPC numbers.**

### 2.2 Laser bureau DFM
Ponoko remains the only bureau with fetched numbers [prior §2.4, §3]: kerf ≈ 0.2 mm, features < 1 mm fragile, parts < 6 mm fall through, stencil bridges ≥ 1 mm, surrounding frame. Sculpteo, RazorLAB, Cutlasercut, Xometry pages were 404/JS this session **[unverified]**. Grafix adds the film-specific laser rules: one sheet at a time (melting), never vinyl/PVC.

### 2.3 Cutter vendor limits (new this session)

| Parameter | Cricut | Silhouette |
|---|---|---|
| Film stencil blade | Fine-Point Blade ("Mylar", "Flexible Stencil Film", "Stencil Film – 0.4 mm") | Standard blades "exposed to a maximum of 1 mm" |
| Thick-stock blade | Knife Blade, Maker only, "up to 3/32 in (2.4mm)"; Maker 5 "some materials up to 1/8 in (3 mm) … we do not guarantee" | Deep Cut / 2 mm Manual / 2 mm Kraft = 2 mm; 3 mm Kraft = 3 mm |
| Machine clearance | — | Curio 5 mm; Cameo 4/5 3 mm; Portrait 2–3, Cameo 3 2 mm; Portrait 1, Cameo 1–2 1 mm |
| Thick-stock material width | "only 11 in (27.9 cm) wide", taped on four sides | — |
| Thick-stock min feature | cuts ≥ pencil diameter; pieces/interior cuts ≥ ¾ in (19 mm) | "dependent on … Machine … Intricacy … Material" |
| Acrylic / plywood | acrylic engrave-only; no plywood setting | balsa ≤ 1.5 mm only |
| Reusable stencil media size | Stencil Film any machine with mat; Smart Stencil 13 in / 25 in matless | Stencil Material 12 × 24 in; Stencil Sheets 8.5 × 11 in |

### 2.4 Stencil-font practice **[unverified]**
No type-design article with bridge-to-stroke ratios was reachable (Wikipedia's *Stencil (typeface)* page only says the face has "breaks … to give it the appearance of the stenciled alphabets"). Leave the k·width rule as a user-tunable convention.

### 2.5 Paint-maker practice
Fetched: Stencil Ease (roller/brush for 7.5–14 mil; spray needs "repositionable spray and light air pressure to reduce bleed"; adhesive-backed 7.5 mil "assures that paint will not seep under"; 1/8 in LLDPE for spray guns, rollers "not recommended" on it) and Annie Sloan (roller on film; varnish the stencil for rigidity; stencil one motif apart). Montana Cans, Rust-Oleum and Royal Design Studio pages were 404 **[unverified]**. Implication: brush/roller load lifts bridges → prefer thicker film or adhesive backing; spray loads nothing mechanically but bleeds under thin film → low tack adhesive + low pressure; pencil tracing loads bridges sideways at every edge → the harshest case for narrow bridges.

### 2.6 Pencil geometry
JIS (via Wikipedia): "0.5 mm" lead = 0.55–0.58 mm actual. Wikipedia also notes 0.5 and 0.7 mm are "the most common lead sizes" and that auto-rotating pencils exist precisely because a worn lead draws a wider, uneven line. No JIS figure was fetched for 0.7 mm **[unverified]**; assume ≥ 0.70 mm actual.

---

## §3 Proposed product rule set

Confidence: **V** verified, **S** supported, **C** convention, **U** unverified/owner. All lengths mm. Every C/U value is user-editable with a "tested by: —" field (§5).

### 3.1 Material presets

| Preset id | Material | Thickness mm (mil) | Min bridge | Min feature / slot | Min island piece | Cutter · blade | Laser kerf | Notes & confidence |
|---|---|---|---|---|---|---|---|---|
| `pet_100` | Mylar/PET film, light | 0.10 (4) | 1.5 **C** | 1.0 **C** | — (islands bridged) | Any plotter, fine-point/1 mm **V**; swivel knife **S**; hot knife **S** | 0.1 **U** | "easiest to cut", least durable, wind-prone **S** |
| `pet_190` (default film) | Mylar/PET film, light-duty | 0.19 (7.5) ≈ owner's 0.18 | 1.5 **C** | 1.0 **C** | — | Plotter fine-point (Maker-class recommended for 7 mil) **S**; hot knife **S** | 0.1 **U** | Owner's 0.18 mm; "slightly less durable" than 10 mil **S** |
| `pet_250` | Mylar/PET film, standard-duty | 0.25 (10) ≈ owner's 0.25 | 1.2 **C** | 1.0 **C** | — | Plotter fine-point (Cricut has 0.4 mm film setting) **S**; laser **V** | 0.15 **U** | "most commonly used … indoor"; fine detail OK **S** |
| `pet_360` | Mylar/PET film, medium-duty | 0.36 (14) | 1.0 **C** | 1.0 **S** (Ponoko floor) | — | Laser **S**; plotter fine-point at max pressure **U** | 0.15 **U** | Roller only on flat surfaces; "not recommended for fine decorative" roller work **S** |
| `petg_laser` | PETG sheet, bureau laser | user (bureau stock) | 1.0 **V** | 1.0 **V** | 6.0 fall-through **V** | Laser bureau | 0.2 **V** | Ponoko [prior §3]; frame required |
| `pp_sheet` | PP folder plastic | user, default 0.3 **U** | 2.0 **U** | 1.5 **U** | — | Plotter fine-point **U**; knife | — | No vendor support; owner-tested only |
| `ldpe_1000` | LDPE "40 mil" | 1.0 (40) | 2.0 **C** | 1.0 **S** | 6.0 **S** | Laser only **S** | 0.2 **U** | Vendor: laser-cut detailed letter stencils; spray |
| `lldpe_1600` / `lldpe_3200` | LLDPE 1/16 in, 1/8 in | 1.6 / 3.2 | 3.0 **C** | 1.0 **S** | 6.0 **S** | Laser only **S** | 0.2–0.3 **U** | Spray-gun contractor stock; rollers/brushes "not recommended" **S** |
| `ply_3` / `acrylic_3` | Plywood / acrylic 3 mm | 3.0 | 3.0 **C** | 1.0 **V** | 6.0 **V** | Laser only **S** (plotters excluded by vendor docs) | 0.2 **V** (acrylic) | Breathing room 1.0 [prior §2.4] |
| `vinyl_adhesive` | Stencil vinyl, single-use | ≈ 0.16 (6) **S** | none needed (transfer tape) | 0.5 **U** | — | Plotter kiss-cut, fine-point **V** | n/a | **Never laser** (PVC) **V**; one use **V** |

Hard constraints to encode per cutter (all **V**): Cricut Knife Blade ≤ 2.4 mm, ≤ 279 mm wide, Maker only, min cut width ≈ 7 mm, min piece 19 mm; Silhouette clearance 1/2/3/5 mm by model, blade exposure 1/2/3 mm by blade; Cricut acrylic = engrave only.

### 3.2 Geometric rules (material-independent)

1. **Island rule** (**V**): every face of the planar map not connected to the frame through uncut material is an island → error; offer bridge / merge / scale.
2. **Bridge width** (**C**): `bridge ≥ max(min_bridge(material), k · ribbon_width)` with `k = 0.25` default, user-editable, range 0–0.5. The `k` term has no source; it only prevents visually spindly bridges on wide ribbons.
3. **Bridge length** (**U**): no source gives a maximum. Expose `max_bridge_length` default *off*; when on, default 20 × bridge width, labelled untested.
4. **Enlarge, don't thin** (**S**): `s = max_i( min_bridge / bridge_i, min_feature / feature_i )`; if `s > 1`, offer "scale design to s" (uniform) before offering "thin" edits; report new overall size against the mat/bed preset [prior §11]. Never auto-shrink gaps.
5. **Pencil / marker offset** (inset applied to every cut edge): 0.5 mm pencil **0.30** (**S**, JIS upper bound); 0.7 mm pencil **0.40** (**U**: nominal/2 + 0.05 tilt allowance); 0.4 mm fineliner **0.20** (**U**); chalk/marker user value; brush/roller/spray **0** (**S**: paint reaches the edge, bleed is a tack/pressure problem not a geometry one). Sanity: offset < 0.5 × smallest gap, else the hole closes.
6. **Kerf compensation** (**V** for laser): outward offset of closed cut contours by kerf/2 when the CAM does not do it [prior §2.1, §2.4]; plotters: 0.
7. **Frame** (**V** requirement, **C** value): closed rectangle around the design; margin default 15 mm, min 10 mm.
8. **One-sheet rule** (**V**): laser/hot-knife export of PET film adds a note "cut one sheet at a time"; vinyl/PVC presets block laser export.

### 3.3 Registration marks (all **C** unless noted)

- Place marks in the frame, outside the design, at **both ends** of the repeat axis, spaced exactly one repeat length `L` apart; the user aligns the "start" marks over the previous print's "end" marks.
- Default mark: crosshair cut as two slots, arm length 6 mm, slot width = max(1.0, min_feature) (**S**: laser 1 mm floor; a zero-width line is not cuttable).
- Pencil-tick variant: round hole ⌀ 2.0 mm (≥ 3 × lead diameter so a 0.58 mm lead reaches the surface) — **C**.
- Asymmetry: add a single notch on one side so a flipped stencil is detectable; for mirrored repeats, emit a second mark set labelled "flip" and mirror the asymmetry.
- Two-layer (over/under) stencils share identical mark positions [prior §3].
- Stiffening tip from Annie Sloan (**S**): "coat of water-based varnish … more rigid" — help text, not geometry.

---

## §4 Validation checks specific to stencils

Extends [prior §12]; new or changed items marked ★.

1. Islands (error) with fix options bridge / merge / scale.
2. Minimum bridge width per material; report narrowest bridge and location.
3. ★ Bridge length over `max_bridge_length` (warning, off by default).
4. Minimum feature / slot width (laser 1 mm **V**; film presets **C**).
5. ★ Minimum island/cut-piece size when the cutter is a plotter knife blade: 19 mm (**V**, Cricut) — else waste pieces disintegrate mid-cut.
6. ★ Material ↔ cutter compatibility: thickness vs machine clearance and blade exposure (Silhouette table), Knife-Blade ≤ 2.4 mm and ≤ 279 mm width (Cricut), acrylic/plywood → laser only; vinyl/PVC → laser forbidden (**V**).
7. Frame present and margin ≥ minimum; marks inside frame, outside design.
8. Pencil-offset sanity: `offset < 0.5 × min_gap`; warn if offset > 0 on a paint preset (probably unintended).
9. ★ Scale-to-legal suggestion computed (rule 3.2-4) whenever checks 2 or 4 fail.
10. Path budget ≤ 5000 (Cricut) and ≤ 3000 points for bureaus [prior §12]; registration slots count toward the budget.
11. Open paths / duplicate segments / forbidden SVG constructs [prior §12].
12. ★ Export note generator: "one sheet at a time" (PET on laser/hot knife), "tape all four sides, ≤ 11 in" (Knife Blade), "weed negatives" (plotter film).

---

## §5 Open items and how to close them

| Item | Status | How to close |
|---|---|---|
| Min bridge width for 100 / 190 / 250 µm PET under pencil tracing | **C** (1.5 / 1.5 / 1.2) | **Tear test (≈ 10 min per gauge):** cut a coupon per gauge with bridges 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 2.5, 3.0 mm wide × 5, 10, 20, 40 mm long (slot geometry mimicking a ribbon gap). Cycle 20×: place, trace every bridge edge with the 0.5 mm pencil at working pressure, lift. Then 20 roller passes, 5 wipe-cleans. Record first visible stretch/tear per (width, length). Set `min_bridge = 1.25 × smallest surviving width`; set `max_bridge_length` from the longest surviving at that width. Store as "tested by / date / tool" on the preset. |
| Pencil offset per tool | **S** (0.30) / **U** | **Calibration (2 min):** cut a 20.00 mm square hole, trace it as the user normally would, measure the drawn square (outer graphite edge) with callipers; `offset = (measured − 20) / 2`. Repeat 3× and average. Ship as an in-app wizard. |
| PP sheet as a material | **U** | Run the tear test on the owner's PP stock; otherwise keep preset hidden behind "custom". |
| Max bridge length | **U** | From the tear test; until then off by default. |
| Bridge/stroke ratio `k` | **U** | Keep editable; collect field data. |
| IPC-7525 web rules | not fetched; non-transferable anyway | Do not pursue for film. |
| Laser kerf in 0.1–0.4 mm PET | **U** (0.1–0.15) | Vernier kerf test per LightBurn guide [prior §2.1] on the actual film. |
| Hot knife vs scalpel curve quality; hand-cut time | **C** | Owner's experience; keep as help text, not a rule. |
| Plotter/hot-knife economics (C7) | **U** | Out of scope for the rule set. |
| Spray/brush guidance from paint makers | partly **S** (Stencil Ease, Annie Sloan) | Montana / Rust-Oleum / Royal Design pages were unreachable; retry later for bridge-shadow masking tips. |
| Stencil-font bridge ratios | **U** | Optional; would only refine `k`. |

**Three most important corrections to the owner's rules:** (1) widen the film band to 0.10–0.36 mm with 0.19 mm as the plotter default and 0.25 mm as the durable default, and make bridge minimums per gauge and *tested*, since the only published floor is Ponoko's 1 mm for laser; (2) raise the pencil inset from 0.25 to 0.30 mm (JIS actual lead 0.55–0.58 mm) and replace the constant with a two-minute calibration; (3) add safety/compatibility gates the notes lack — never laser vinyl/PVC film, cut PET one sheet at a time, and block plywood/acrylic on plotters because Cricut and Silhouette documentation excludes them.

---

## §6 Sources fetched (this session)

Primary (manufacturer/vendor):
- Grafix — Dura-Lar product page: https://www.grafixarts.com/products/dura-lar-film/
- Grafix — General FAQs (stencil film recommendation, mil↔mm chart, Clear-Lay warning): https://www.grafixarts.com/plastic-film-questions/
- Grafix — Dura-Lar FAQ (outdoor life, laser-cuttable adhesive film, heat): https://www.grafixarts.com/dura-lar-faqs/
- Stencil Ease — Stencil Material Selection Guide (thickness table, Mylar grades, LDPE/LLDPE, adhesive/vinyl): https://www.stencilease.com/pages/stencil-material-selection-guide
- Stencil Ease — Stencil Material for Cricut Cutters (4/5/6/7 mil guidance, vinyl single-use): https://www.stencilease.com/collections/stencil-material-for-cricut-cutters
- Stencil Ease — Blank Mylar Sheets (gauges offered): https://www.stencilease.com/collections/blank-mylar-sheets
- Stencil Ease — Gyro-Cut craft cutting tool (manual kit, material guide): https://www.stencilease.com/products/gyro-cut-craft-cutting-tool-free-shipping
- Stencil Ease — Custom stencils overview (multi-overlay): https://www.stencilease.com/pages/custom-stencils-1
- Cricut Help — All about Cricut Knife Blade (2.4 mm, ¾ in, pencil-width, 11 in): https://help.cricut.com/hc/en-us/articles/360009431954-All-about-Cricut-Knife-Blade
- Cricut Help — Which materials can I cut (Mylar, Stencil Film 0.4 mm, acrylic engrave-only, Maker 5 3 mm note): https://help.cricut.com/hc/en-us/articles/360009504773-Which-materials-can-I-cut-with-my-Cricut-smart-cutting-machine
- Cricut Help — Smart Stencil / Stencil Film Instructions: https://help.cricut.com/hc/en-us/articles/360009555913-Smart-Stencil-Stencil-Film-Instructions
- Silhouette America Support — Features (cutting machines): clearance and blade limits: https://silhouetteamerica.freshdesk.com/support/solutions/articles/35000273078-features-cutting-machines-
- Silhouette America Support — About the Kraft Blade: https://silhouetteamerica.freshdesk.com/support/solutions/articles/35000206375-about-the-kraft-blade
- Silhouette America Support — Materials (stencil materials, islands/bridges, balsa ≤ 1.5 mm): https://silhouetteamerica.freshdesk.com/support/solutions/articles/35000273075-materials-cutting-machines-
- Blick — Walnut Hollow Creative Versa-Tool (950 °F / 510 °C, stencil cutting): https://www.dickblick.com/products/walnut-hollow-creative-versa-tool/
- Beta LAYOUT — SMD stencils (steel foil 50–300 µm): https://www.beta-layout.com/stencil/
- Annie Sloan — How to create a repeat pattern with a stencil: https://www.anniesloan.com/techniques/how-to-create-a-repeat-pattern-using-an-annie-sloan-stencil/

Secondary:
- Wikipedia — Mechanical pencil (JIS 0.5 mm lead = 0.55–0.58 mm): https://en.wikipedia.org/wiki/Mechanical_pencil
- Wikipedia — Stencil (typeface) (no design rules): https://en.wikipedia.org/wiki/Stencil_(typeface)

Not reachable / no usable text this session: IPC shop & IPC-7525 PDF TOC; Walnut Hollow site (transport error); Stencil Ease FAQ pages (404); Grafix die-cut test PDF (binary); Royal Design Studio, Montana Cans, Rust-Oleum, Annie Sloan generic how-to (404); Sculpteo, RazorLAB, Cutlasercut, Eurocircuits, Altium, Sierra Circuits guideline pages (404); OSH Stencils (JS-only); StencilGirl FAQ (404); DuckDuckGo/Bing (bot check / irrelevant). Fiskars/X-Acto specs, Melinex datasheets and road-marking stencil standards were not attempted after the above failures and remain **[unverified]**.
