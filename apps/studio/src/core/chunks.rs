//! DisplayList → keyed, memoisable chunks.
//!
//! The canvas draws a list as runs (`<g>` per [`Run`]), each split into
//! chunks of a few consecutive items, each chunk drawn by one memoised
//! component. After an edit only the chunks whose items changed re-render and
//! only the `<path>`s whose `d` or paint changed are replaced, so a Break
//! toggle on a 20×20 Grid touches a few hundred of its 2 320 DOM nodes instead
//! of rewriting every one after the toggled Crossing.
//!
//! * Every item gets a **key**: a hash of what it draws (`d` and paint), not
//!   of its position (`z`) or `id`, so inserting or removing an item does not
//!   shift the keys of the others, and an item whose `id` was renumbered
//!   (`crossing-N` after a removed Crossing) keeps its node and gets the new
//!   `id` patched in place.
//! * Chunk boundaries are **content-defined**: a chunk ends after an item whose
//!   key is ≡ 0 mod [`CHUNK_TARGET`] (and at [`CHUNK_MAX`] items), so an edit
//!   moves boundaries only around the items it changed. The chunk's DOM key
//!   comes from its last item, retaining the chunk when its start changes but
//!   its end anchor survives. Items moving across chunks still remount.
//! * A chunk's **data** ([`ChunkData`], owned copies of its items' `id`, `d`
//!   and paint) is materialised only when the chunk is drawn and is shared
//!   between successive lists through a [`ChunkCache`]: an unchanged chunk
//!   gets the same `Rc`, which is what the chunk component compares. Cache
//!   hits are verified item by item, so a hash collision can cost time but
//!   can never draw stale content.
//!
//! Keys only steer Dioxus's diff; the DOM always equals the list drawn.
//! Lists over the LOD budget use [`ChunkCache::scoped`] instead: the culling
//! index supplies visible ordinals, and only those paths are hashed/copied.
//! This avoids full-list chunk construction on the first detail frame.

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;

use super::editor_list::EditorList as DisplayList;
use knotwork_render::{DisplayItem, ResolvedPaint};

use super::derive::{ListRuns, Run, is_detail};
use super::geometry::RectMm;

/// A fixed-depth spatial index of item bounds. Each item lives in exactly one
/// cell: the smallest quadtree cell enclosing its bounds. Long Strand paths
/// stay in ancestors; small Crossing paths occupy leaves. Queries verify exact
/// bounds and may stop as soon as the LOD budget is exceeded.
///
/// Built with the list, without reading or hashing any path data. Small lists
/// use the linear path to avoid paying for an index on synchronous edits.
#[derive(Clone, Debug, Default)]
pub struct CullIndex {
    cells: std::sync::Arc<[Vec<usize>]>,
    size: (f64, f64),
}

impl CullIndex {
    const DEPTH: usize = 5;

    /// Index only lists that can exceed the detail budget.
    pub fn new(list: &DisplayList) -> Self {
        if list.len() <= super::derive::LOD_ITEM_BUDGET {
            return Self::default();
        }
        let mut out = Self {
            cells: Default::default(),
            size: (list.header().size.width.max(1.0), list.header().size.height.max(1.0)),
        };
        let mut cells = vec![Vec::new(); ((1 << (2 * (Self::DEPTH + 1))) - 1) / 3];
        list.visit_bounds(|i, b| {
            let (x0, x1) = (out.bin(b.x0, out.size.0), out.bin(b.x1, out.size.0));
            let (y0, y1) = (out.bin(b.y0, out.size.1), out.bin(b.y1, out.size.1));
            let differing = (x0 ^ x1) | (y0 ^ y1);
            let shift = usize::BITS as usize - differing.leading_zeros() as usize;
            let depth = Self::DEPTH - shift;
            let cell = Self::offset(depth) + (y0 >> shift) * (1 << depth) + (x0 >> shift);
            cells[cell].push(i);
        });
        out.cells = cells.into();
        out
    }

    fn offset(depth: usize) -> usize {
        ((1 << (2 * depth)) - 1) / 3
    }

    fn bin(&self, value: f64, size: f64) -> usize {
        ((value / size * (1 << Self::DEPTH) as f64).floor() as isize).clamp(0, (1 << Self::DEPTH) - 1) as usize
    }

    /// Visits visible item ordinals (spatial order), until `visit` returns false.
    /// The caller sorts ordinals before drawing, preserving DisplayList order.
    pub fn visit(&self, list: &DisplayList, view: &RectMm, mut visit: impl FnMut(usize) -> bool) {
        let mut test = |i: usize| {
            let b = list.bbox(i);
            !view.intersects(&RectMm { x0: b.x0, y0: b.y0, x1: b.x1, y1: b.y1 }) || visit(i)
        };
        if self.cells.is_empty() {
            for i in 0..list.len() {
                if !test(i) {
                    return;
                }
            }
            return;
        }
        let (x0, x1) = (self.bin(view.x0, self.size.0), self.bin(view.x1, self.size.0));
        let (y0, y1) = (self.bin(view.y0, self.size.1), self.bin(view.y1, self.size.1));
        for depth in 0..=Self::DEPTH {
            let shift = Self::DEPTH - depth;
            for y in (y0 >> shift)..=(y1 >> shift) {
                for x in (x0 >> shift)..=(x1 >> shift) {
                    for &i in &self.cells[Self::offset(depth) + y * (1 << depth) + x] {
                        if !test(i) {
                            return;
                        }
                    }
                }
            }
        }
    }
}

/// Mean chunk length aimed at (a power of two).
pub const CHUNK_TARGET: u64 = 8;
/// Longest chunk (the visibility mask of a chunk is one `u64`).
pub const CHUNK_MAX: usize = 64;

/// A fast 64-bit hash (FxHash-style word mixing with a final avalanche).
/// Quality only affects how much is re-rendered, never what is drawn.
#[derive(Clone, Copy)]
struct Fx(u64);

const FX_K: u64 = 0x517c_c1b7_2722_0a95;

impl Fx {
    const fn new() -> Fx {
        Fx(0x243f_6a88_85a3_08d3)
    }

    #[inline]
    fn add(&mut self, w: u64) {
        self.0 = (self.0.rotate_left(5) ^ w).wrapping_mul(FX_K);
    }
}

impl Hasher for Fx {
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for w in words {
            self.add(u64::from_le_bytes(*w));
        }
        if !rest.is_empty() {
            let mut b = [0u8; 8];
            b[..rest.len()].copy_from_slice(rest);
            self.add(u64::from_le_bytes(b) ^ ((rest.len() as u64) << 56));
        }
    }

    fn write_u8(&mut self, i: u8) {
        self.add(u64::from(i));
    }

    fn write_u32(&mut self, i: u32) {
        self.add(u64::from(i));
    }

    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }

    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }

    fn finish(&self) -> u64 {
        // MurmurHash3 fmix64: every output bit depends on every input bit,
        // so the low bits used for boundaries are well mixed.
        let mut h = self.0;
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 33;
        h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        h ^ (h >> 33)
    }
}

fn mix(a: u64, b: u64) -> u64 {
    let mut h = Fx::new();
    h.add(a);
    h.add(b);
    h.finish()
}

fn hash_paint(p: &ResolvedPaint, h: &mut Fx) {
    p.fill.hash(h);
    core::mem::discriminant(&p.fill_rule).hash(h);
    p.stroke.hash(h);
    h.add(p.stroke_width.to_bits());
    core::mem::discriminant(&p.linecap).hash(h);
    core::mem::discriminant(&p.linejoin).hash(h);
    match &p.dash {
        None => h.add(0),
        Some(d) => {
            h.add(1 + d.len() as u64);
            for v in d {
                h.add(v.to_bits());
            }
        }
    }
    h.write_u32(p.opacity.to_bits());
}

/// The content key of an item: what it draws (`d` and paint), not where it
/// sits in the list or what its `id` is.
pub fn item_key(it: &DisplayItem) -> u64 {
    let mut h = Fx::new();
    it.d.hash(&mut h);
    hash_paint(&it.paint, &mut h);
    h.finish()
}

/// `key`, or a variant of it not yet in `seen` (keys must be unique among
/// siblings).
fn unique(mut key: u64, seen: &mut HashSet<u64>) -> u64 {
    let mut n = 0u64;
    while !seen.insert(key) {
        n += 1;
        key = mix(key, n);
    }
    key
}

/// A chunk: consecutive items of one run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    /// First item.
    pub start: usize,
    /// One past the last item.
    pub end: usize,
    /// DOM key from the last item (unique within its run).
    pub key: u64,
    /// Hash of everything the chunk draws (keys and ids), for [`ChunkCache`].
    pub hash: u64,
    /// Bit `i` set: item `start + i` is dropped at the Reduced LOD ([`is_detail`]).
    pub detail: u64,
}

impl Span {
    /// Items.
    pub fn range(&self) -> Range<usize> {
        self.start..self.end
    }

    /// The visibility mask of this chunk from per-item flags (bit `i` = item
    /// `start + i`), with detail items dropped when `reduced`.
    pub fn mask(&self, bits: &[bool], reduced: bool) -> u64 {
        let mut m = 0u64;
        for (i, b) in bits.get(self.range()).unwrap_or(&[]).iter().enumerate() {
            m |= u64::from(*b) << i;
        }
        if reduced { m & !self.detail } else { m }
    }
}

/// The chunks of one [`Run`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunChunks {
    /// DOM key (unique within the list): a pass or layer group by its name, a
    /// Strand group by its first item's key, so that it keeps its node when
    /// its Strand index changes.
    pub key: u64,
    /// Its spans in [`Chunking::spans`].
    pub spans: Range<usize>,
}

/// A list split into keyed chunks (one per [`ListRuns`], computed on first use).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Chunking {
    /// DOM key per item (content key, unique within its chunk).
    pub keys: Vec<u64>,
    /// All chunks, in list order.
    pub spans: Vec<Span>,
    /// One entry per [`ListRuns::runs`] entry.
    pub runs: Vec<RunChunks>,
}

impl Chunking {
    /// Chunks `lr`.
    pub fn new(lr: &ListRuns) -> Chunking {
        let list = &lr.list;
        let mut keys: Vec<u64> = (0..list.len()).map(|i| item_key(&list.item(i))).collect();
        let mut spans: Vec<Span> = Vec::with_capacity(list.len() / CHUNK_TARGET as usize + lr.runs.len());
        let mut runs = Vec::with_capacity(lr.runs.len());
        let mut run_keys = HashSet::new();
        let mut span_keys = HashSet::new();
        let mut item_keys = HashSet::new();
        for Run { start, end, strand, .. } in lr.runs.iter().cloned() {
            let first_span = spans.len();
            span_keys.clear();
            let mut s = start;
            while s < end {
                let mut e = s;
                item_keys.clear();
                let mut hash = Fx::new();
                let mut detail = 0u64;
                loop {
                    let k = unique(keys[e], &mut item_keys);
                    keys[e] = k;
                    hash.add(k);
                    list.item(e).id.hash(&mut hash);
                    detail |= u64::from(is_detail(list, e)) << (e - s);
                    e += 1;
                    // Boundaries come from the content key, so they do not move
                    // when items are inserted or removed elsewhere.
                    if e == end || e - s == CHUNK_MAX || k.is_multiple_of(CHUNK_TARGET) {
                        break;
                    }
                }
                let key = unique(keys[e - 1], &mut span_keys);
                spans.push(Span { start: s, end: e, key, hash: hash.finish(), detail });
                s = e;
            }
            let key = match strand {
                // A Strand group is renumbered when Strands merge or split:
                // keyed by what it draws, so that it keeps its node.
                Some(_) => keys[start],
                // Pass and layer groups are structural: keyed by name.
                _ => {
                    let mut h = Fx::new();
                    list.role_group(start).1.hash(&mut h);
                    core::mem::discriminant(&list.role_group(start).2).hash(&mut h);
                    h.finish()
                }
            };
            runs.push(RunChunks { key: unique(key, &mut run_keys), spans: first_span..spans.len() });
        }
        Chunking { keys, spans, runs }
    }
}

/// One item as drawn: its DOM key, `id`, `d` and paint.
#[derive(Clone, Debug, PartialEq)]
pub struct ChunkItem {
    /// DOM key.
    pub key: u64,
    /// Source ordinal for demand-assembled large-list paths. Unlike an
    /// occurrence counted among visible siblings, it stays fixed while panning
    /// past identical paths. Small content-defined chunks use run occurrences.
    pub ordinal: Option<usize>,
    /// `id` attribute.
    pub id: Option<String>,
    /// Path data.
    pub d: String,
    /// Paint (→ attributes through `knotwork_render::paint_attrs`).
    pub paint: ResolvedPaint,
}

/// The items of one chunk, owned so that the chunk component can keep them
/// across lists without keeping the list alive.
#[derive(Clone, Debug, PartialEq)]
pub struct ChunkData {
    /// Items in list order.
    pub items: Vec<ChunkItem>,
}

impl ChunkData {
    /// Copies the items of `span`.
    pub fn new(list: &DisplayList, ch: &Chunking, span: &Span) -> ChunkData {
        let items = span
            .range()
            .map(|i| {
                let it = list.item(i);
                ChunkItem {
                    key: ch.keys[i],
                    ordinal: None,
                    id: it.id.clone(),
                    d: it.d.clone(),
                    paint: it.paint.clone(),
                }
            })
            .collect();
        ChunkData { items }
    }

    /// True when this draws exactly the items of `span` (exact comparison).
    pub fn matches(&self, list: &DisplayList, ch: &Chunking, span: &Span) -> bool {
        self.items.len() == span.end - span.start
            && self.items.iter().zip(span.range()).all(|(c, i)| {
                let it = list.item(i);
                c.ordinal.is_none() && c.key == ch.keys[i] && c.d == it.d && c.id == it.id && c.paint == it.paint
            })
    }
}

/// Chunk data shared between successive renders: an unchanged chunk yields
/// the same `Rc` (by content, verified), which the memoised component
/// compares by pointer.
#[derive(Debug, Default)]
pub struct ChunkCache {
    /// Chunks of the last completed render.
    live: HashMap<u64, Rc<ChunkData>>,
    /// Chunks used by the render in progress.
    next: HashMap<u64, Rc<ChunkData>>,
}

impl ChunkCache {
    /// Assemble only the requested items, in source order. No whole-list chunk
    /// boundaries or hashes are required. Exact verification prevents stale
    /// paint/IDs even if a hash collides or the list is replaced.
    pub fn scoped(&mut self, list: &DisplayList, indices: &[usize]) -> Rc<ChunkData> {
        let items: Vec<_> = indices.iter().map(|&i| list.item(i)).collect();
        let keys: Vec<_> = items.iter().map(item_key).collect();
        let mut hash = Fx::new();
        for ((&i, &key), it) in indices.iter().zip(&keys).zip(&items) {
            hash.add(key);
            i.hash(&mut hash);
            it.id.hash(&mut hash);
        }
        let hash = hash.finish();
        let matches = |data: &&Rc<ChunkData>| {
            data.items.len() == indices.len()
                && data.items.iter().zip(indices).zip(&keys).zip(&items).all(|(((c, &i), &key), it)| {
                    c.ordinal == Some(i) && c.key == key && c.d == it.d && c.id == it.id && c.paint == it.paint
                })
        };
        let hit = [&self.next, &self.live].into_iter().find_map(|map| map.get(&hash).filter(matches).cloned());
        let data = hit.unwrap_or_else(|| {
            Rc::new(ChunkData {
                items: indices
                    .iter()
                    .zip(keys)
                    .zip(&items)
                    .map(|((&i, key), it)| ChunkItem {
                        key,
                        ordinal: Some(i),
                        id: it.id.clone(),
                        d: it.d.clone(),
                        paint: it.paint.clone(),
                    })
                    .collect(),
            })
        });
        self.next.insert(hash, data.clone());
        data
    }

    /// The data of `span`, reused when an equal chunk was drawn last time.
    pub fn get(&mut self, list: &DisplayList, ch: &Chunking, span: &Span) -> Rc<ChunkData> {
        let hit = [&self.next, &self.live]
            .into_iter()
            .find_map(|map| map.get(&span.hash).filter(|d| d.matches(list, ch, span)).cloned());
        let d = hit.unwrap_or_else(|| Rc::new(ChunkData::new(list, ch, span)));
        self.next.insert(span.hash, d.clone());
        d
    }

    /// Ends a render: chunks it did not use are dropped.
    pub fn sweep(&mut self) {
        self.live = std::mem::take(&mut self.next);
    }

    /// Chunks kept.
    pub fn len(&self) -> usize {
        self.live.len()
    }

    /// True when nothing is kept.
    pub fn is_empty(&self) -> bool {
        self.live.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::derive::{Derived, ViewChoice};
    use crate::core::doc::DocState;
    use knotwork_core::{Break, Design, GridSource, Pivot};
    use knotwork_format::Document;
    use knotwork_geom::Style;

    fn lists(cols: u32, rows: u32, breaks: &[(i32, i32, Break)], view: ViewChoice) -> Rc<super::super::derive::Lists> {
        let mut d = DocState::new(Document::new(Design::grid(GridSource::new(cols, rows)), Style::default()));
        for (x, y, b) in breaks {
            d.document.design.set_break(Pivot::new(*x, *y), *b).unwrap();
        }
        let mut der = Derived::default();
        der.derive_sync(&d, view);
        der.lists.clone().unwrap()
    }

    #[test]
    fn spans_cover_every_run_in_order_with_unique_keys() {
        for view in ViewChoice::ALL {
            let l = lists(9, 7, &[(4, 3, Break::Horizontal)], view);
            for lr in [Some(&l.main), l.skeleton.as_ref(), l.overlay.as_ref().map(|o| &*o.0)].into_iter().flatten() {
                let ch = lr.chunks();
                assert_eq!(ch.runs.len(), lr.runs.len());
                let mut run_keys = HashSet::new();
                for (run, rc) in lr.runs.iter().zip(&ch.runs) {
                    assert!(run_keys.insert(rc.key), "run keys unique");
                    let spans = &ch.spans[rc.spans.clone()];
                    assert_eq!(spans.first().unwrap().start, run.start);
                    assert_eq!(spans.last().unwrap().end, run.end);
                    let mut span_keys = HashSet::new();
                    for w in spans.windows(2) {
                        assert_eq!(w[0].end, w[1].start, "contiguous");
                    }
                    for sp in spans {
                        assert!(sp.end > sp.start && sp.end - sp.start <= CHUNK_MAX);
                        assert!(span_keys.insert(sp.key), "chunk keys unique within a run");
                        let item_keys: HashSet<_> = sp.range().map(|i| ch.keys[i]).collect();
                        assert_eq!(item_keys.len(), sp.end - sp.start, "item keys unique within a chunk");
                        for i in sp.range() {
                            assert_eq!(sp.detail >> (i - sp.start) & 1 == 1, is_detail(&lr.list, i));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_toggle_keeps_most_chunks() {
        let before = lists(20, 20, &[], ViewChoice::Finished);
        let after = lists(20, 20, &[(20, 19, Break::Horizontal)], ViewChoice::Finished);
        let (a, b) = (before.main.chunks(), after.main.chunks());
        let old: HashSet<u64> = a.spans.iter().map(|s| s.hash).collect();
        let kept = b.spans.iter().filter(|s| old.contains(&s.hash)).count();
        // Two Strands merge: their Crossings' redraws change and the Crossing
        // ids after the removed one renumber; everything else is kept.
        assert!(kept * 2 > b.spans.len(), "kept {kept} of {} chunks", b.spans.len());
        let old_keys: HashSet<u64> = a.keys.iter().copied().collect();
        let same = b.keys.iter().filter(|k| old_keys.contains(k)).count();
        assert!(same + 200 > b.keys.len(), "{same} of {} item keys kept", b.keys.len());
    }

    #[test]
    fn cache_reuses_equal_chunks_and_verifies() {
        let before = lists(8, 6, &[], ViewChoice::Finished);
        let after = lists(8, 6, &[(8, 5, Break::Vertical)], ViewChoice::Finished);
        let mut cache = ChunkCache::default();
        let (l0, c0) = (&before.main.list, before.main.chunks());
        let first: Vec<_> = c0.spans.iter().map(|s| cache.get(l0, c0, s)).collect();
        cache.sweep();
        assert_eq!(cache.len(), c0.spans.iter().map(|s| s.hash).collect::<HashSet<_>>().len());
        let (l1, c1) = (&after.main.list, after.main.chunks());
        let mut reused = 0;
        for s in &c1.spans {
            let d = cache.get(l1, c1, s);
            assert!(d.matches(l1, c1, s));
            assert_eq!(*d, ChunkData::new(l1, c1, s));
            reused += usize::from(first.iter().any(|f| Rc::ptr_eq(f, &d)));
        }
        assert!(reused > 0);
        cache.sweep();
        // A forged hash collision is caught by the verification.
        let s0 = c1.spans[0].clone();
        let mut forged = c1.spans[1].clone();
        forged.hash = s0.hash;
        let d = cache.get(l1, c1, &forged);
        assert_eq!(*d, ChunkData::new(l1, c1, &forged));
    }

    #[test]
    fn masks_follow_bits_and_detail() {
        let sp = Span { start: 2, end: 6, key: 0, hash: 0, detail: 0b0101 };
        let bits = [false, false, true, true, false, true, true];
        assert_eq!(sp.mask(&bits, false), 0b1011);
        assert_eq!(sp.mask(&bits, true), 0b1010);
    }
}
