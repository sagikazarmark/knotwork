# Pattern packs: make one, share it, install one

A **Pattern pack** is a plain folder of Templates and Presets — and, for teaching,
lesson flows, exercises and corpus entries with their messages — that anyone can
copy, read and share without tooling (`CONTEXT.md`). This page is the how-to; the
file shapes are in the [format reference](format.md#16-pattern-packs) §16, the
commands in the [CLI reference](cli.md#knotwork-pack), the rules in
`docs/spec/05-format.md` §6.5 and `docs/spec/08-analysis-education.md` §6.

A worked example ships with Knotwork: [`packs/examples/acme-corners/`](../../packs/examples/acme-corners)
(`acme.corners`, CC0-1.0) — two rectangular frames whose Corner units are Capsules,
and a leather-tooling Style.

## Packs are files — there is no gallery

Knotwork has no online gallery, no accounts and no upload (ADR 0007). A pack moves the
way any document does: you build it into one `.knotpack` file and send it by mail,
put it on a USB stick, a shared drive, a class page or your own website; the person
who receives it chooses to import it. Knotwork never fetches a pack, a `homepage` or a
thumbnail by itself, and the app keeps imported packs on the device only (in its
local storage). Nothing about who made or used a pack is
collected anywhere.

## 1. Start a pack

```sh
knotwork pack new acme-corners --id acme.corners --author "Acme Stencils"
```

makes the folder:

```text
acme-corners/
  pack.json      id, name, version 0.1.0, licence (CC0-1.0 unless --licence), min_app_version
  README.md      what the pack is (edit it)
  LICENSE        the licence text (CC0's dedication by default)
  templates/     Template Documents (*.knot)
  presets/       Style, Material, Profile and Tool presets (*.style.json, *.material.json, …)
  heads/         Zoomorph glyphs (*.json)
  thumbs/        thumbnails (`knotwork pack thumbs .` makes them)
```

**The id** is `vendor.name`: lowercase letters, digits, `_` and `-`, joined by dots.
Pick a vendor word that is yours (your name, shop or school). Every item in the pack
— Template, preset, glyph, lesson — gets an id in that namespace
(`acme.corners.leather`); Templates get `<pack id>.<file name>` unless the manifest
says otherwise. `knot.*` belongs to the packs bundled with Knotwork.

You can also make a pack in the app: **Packs ▸ Save my work as a pack** puts the open
Design (with its Capsules) as a Template, its Style as a preset and your calibrated
Materials into one sealed `.knotpack`.

## 2. Add content

* **Templates**: save a Design (`Document ▸ Save`), set `"template": true` in its `meta`
  (or leave it: `validate` reminds you), and put the `.knot` file in `templates/`.
  List it in `pack.json` `templates` to give it a title, a category (`plait`,
  `border`, …), tags and notes; unlisted files are found by scanning the folder.
  Capsules travel inside a Template's `capsule_library` — the example's Corner units
  are Capsules referenced by `{ "ref": … }`.
* **Presets**: `knotwork presets show knot.bold > presets/bold.style.json` is a start;
  change the `id` to your namespace and the `version` whenever the values change —
  Documents remember the version they were made with (below).
* **Glyphs**: `knotwork glyphs show knot.heads.hound -o heads/wolf.json`, then edit.
* **Lessons, exercises, corpus entries, messages**: see format.md §16.2–§16.4.

Check it as you go:

```sh
knotwork pack validate acme-corners    # every issue, exit 2 on errors
knotwork pack list acme-corners        # what the pack holds
knotwork pack thumbs acme-corners      # thumbs/*.svg
```

## 3. Choose a licence (ADR 0008)

A pack you share **must** say how others may use it: `knotwork pack build` refuses one
without a `licence`. Give an [SPDX](https://spdx.org/licenses/) expression and put the
licence text in `LICENSE`.

* **`CC0-1.0`** (the default and Knotwork's own choice for bundled designs): anyone may use,
  change and sell what they make from your pack, with no attribution owed. This is
  what makers selling tattoos, stencils, leatherwork and rings need most, and what
  Knotwork's bundled Templates and glyphs use.
* **`CC-BY-4.0`**: free use, including commercial, with credit to you. Say in the README
  how you want to be credited.
* **Non-commercial or share-alike licences** (`CC-BY-NC-4.0`, `CC-BY-SA-4.0`) are allowed
  in your own pack, but they restrict what people can do with the *things they make*:
  say so clearly in the README. Knotwork never bundles such packs (ADR 0008), and a
  teacher or maker should check before using one.
* Only license what is yours. A reconstruction of a historical object is your own
  schematic Design; cite the object and the publication, and do not include
  photographs or scans you have no right to share (the bundled corpus shows the
  pattern: a citation, an image licence note, no image).

The licence of the pack covers its files. Documents a user makes from your Templates
are theirs (ADR 0008: user outputs are unrestricted) unless your licence says
otherwise — which is another reason to prefer CC0 or CC-BY.

## 4. Build the file to share

```sh
knotwork pack build acme-corners            # → acme.corners-0.1.0.knotpack
knotwork pack info acme.corners-0.1.0.knotpack
```

`build` validates the pack, drops junk (dot files, `__MACOSX/`, `Thumbs.db`), writes
the **content hash** (`content_sha256`, a SHA-256 over every file) into the archived
`pack.json` and zips it deterministically — the same folder gives the same bytes on
every machine, so a pack can be checked and compared. `info` shows the manifest,
counts, the hash and whether the files still match it (`verified`), plus the format
and `min_app_version` the pack needs.

Bump `version` in `pack.json` for every release you share; the app and the CLI show
which version is installed and which one an import replaces.

A `.knotpack` is an ordinary ZIP: anyone can open it with any zip tool to see what is
inside. Zipping the folder by hand works too (the pack is then *unsealed*: it installs,
with no hash to check).

## 5. Install a pack

**In the app**: **Packs ▸ Import pack…**, pick the `.knotpack`. Knotwork reads it,
checks the hash and validates it, and shows a report **before** anything is installed:
the licence, errors and warnings, which items would replace ones you already have, and
which version it replaces. **Install** is only offered when there is no error and the
files match their hash. Imported packs are listed on the Packs page with their
licence, counts and seal; switch one off to hide its Templates and presets without
removing it, export it again as a `.knotpack`, or remove it. Find its Templates
under **Document ▸ New ▸ From Template** and its Style presets in the Style
inspector. Packs larger than 1 MB work
for the session but are not kept after Knotwork closes (the browser's local storage is
small); import them again next time.

**On the command line**:

```sh
knotwork --presets-dir ~/.knot pack install acme.corners-0.1.0.knotpack
knotwork --presets-dir ~/.knot pack list
knotwork --presets-dir ~/.knot render my.knot --style acme.corners.leather -o my.svg
knotwork --presets-dir ~/.knot pack uninstall acme.corners
```

Installed packs live in `<presets-dir>/packs/<id>/` (or `--packs-dir`); a pack folder
copied there by hand works too. `install` refuses packs whose files do not match their
hash (`--force` overrides) and packs with validation errors, and reports what each
item **shadows**.

## Shadowing and versions

Ids are resolved latest-first: loose preset files in `--presets-dir`, then installed
packs (the last installed first), then what ships with Knotwork. A pack may deliberately
replace a bundled item — say a calibrated `pet_190` Material — and both the CLI
(`install`) and the app (the import report and the Packs list) say so.

A Document stores the presets it was made with **and a copy of their values**
(`presets_inline`). If the installed preset of that id has another version, or the
same version with other values, the Document's copy is used and you are told
(`PresetVersionDiffers`), so installing or updating a pack never silently changes a
finished design; removing a pack does not change it either.

## Checklist before sharing

- [ ] `knotwork pack validate` shows no errors (and you read the warnings).
- [ ] Ids are in your namespace; nothing is `knot.*` unless you mean to replace it.
- [ ] `licence` is set, `LICENSE` holds its text, the README says how to credit you.
- [ ] Every image, citation and reconstruction is yours to share.
- [ ] `version` is bumped; `knotwork pack build` and `knotwork pack info` say `verified`.
