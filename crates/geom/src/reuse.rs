//! Exact numeric reach inputs, retained independently of Scene metadata.
//! Local and original-global calculations occupy separate key namespaces. Keys
//! use full float bits; there is no quantisation or approximate matching.
use alloc::{collections::BTreeMap, sync::Arc, vec::Vec};

/// Maximum estimated bytes retained by one reach snapshot.
pub const MAX_BYTES: usize = 8 * 1024 * 1024;
const GENERATIONS: usize = 3;
const GENERATION_BYTES: usize = MAX_BYTES / GENERATIONS;
pub(crate) const MAX_KEY_WORDS: usize = 2048;

/// Immutable reach calculations from a completed layout. Up to three generations
/// retain an estimated 8 MiB total; clones of the Arc share all entries. No
/// topology or Scene is retained. An exact numeric match is required for reuse.
#[derive(Debug, Default)]
pub struct LayoutReuse {
    generations: Vec<Arc<Entries>>,
}

#[derive(Debug, Default)]
struct Entries {
    // Two independently computed over-direction pairs for canonical windows;
    // directional fallback entries use the first pair and zero the second.
    entries: BTreeMap<Arc<[u64]>, [f64; 4]>,
    bytes: usize,
}

#[cfg(feature = "layout-profile")]
std::thread_local! {
    static DISPOSAL_MS: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

#[cfg(feature = "layout-profile")]
impl Drop for Entries {
    fn drop(&mut self) {
        let start = std::time::Instant::now();
        drop(core::mem::take(&mut self.entries));
        DISPOSAL_MS.with(|ms| ms.set(ms.get() + start.elapsed().as_secs_f64() * 1000.0));
    }
}

impl LayoutReuse {
    /// Takes native diagnostic time spent destroying generation entries.
    #[cfg(feature = "layout-profile")]
    pub fn take_disposal_ms() -> f64 {
        DISPOSAL_MS.with(|ms| ms.replace(0.0))
    }

    /// Conservative retained bytes, counting shared keys once per generation.
    /// Excludes the small snapshot header and generation-pointer array.
    pub fn bytes(&self) -> usize {
        self.generations.iter().map(|g| g.bytes).sum()
    }
}

/// Reach reuse work in one layout.
#[derive(Clone, Copy, Debug, Default)]
pub struct LayoutReuseStats {
    /// Full-equality numeric input matches.
    pub hits: usize,
    /// Cacheable reaches computed fresh.
    pub misses: usize,
    /// Traces whose input footprint is ineligible or too large.
    pub bypasses: usize,
    /// Conservative retained allocation estimate for the new snapshot.
    pub bytes: usize,
    /// Matches in each previous generation, newest first.
    pub generation_hits: [usize; GENERATIONS],
    /// Exact map lookups, excluding insertion.
    pub probes: usize,
    /// Words prepared for cacheable reaches.
    pub key_words: usize,
    /// Key preparations that grow their temporary word buffer.
    pub key_buffer_growths: usize,
    /// Native diagnostic key encoding time (local geometry preparation occurs
    /// before this timer, and is included in Crossing/layout time).
    #[cfg(feature = "layout-profile")]
    pub key_ms: f64,
    /// Native diagnostic lookup time.
    #[cfg(feature = "layout-profile")]
    pub lookup_ms: f64,
    /// Native diagnostic miss computation time.
    #[cfg(feature = "layout-profile")]
    pub compute_ms: f64,
    /// Native diagnostic insertion/allocation time.
    #[cfg(feature = "layout-profile")]
    pub retain_ms: f64,
}

pub(crate) struct ReuseBuild {
    previous: Option<Arc<LayoutReuse>>,
    next: Entries,
    stats: LayoutReuseStats,
    // Refill in place on both hits and misses. Only retained misses need an
    // owned key; a full generation must not allocate discarded Arc slices.
    key: Vec<u64>,
}

impl ReuseBuild {
    pub(crate) fn new(previous: Option<Arc<LayoutReuse>>) -> Self {
        Self { previous, next: Entries::default(), stats: LayoutReuseStats::default(), key: Vec::new() }
    }

    pub(crate) fn reach(
        &mut self,
        prepare: impl FnOnce(&mut Vec<u64>) -> Option<()>,
        compute: impl FnOnce() -> [f64; 2],
    ) -> [f64; 2] {
        let value = self.reach_pair(prepare, || {
            let [a, b] = compute();
            [a, b, 0.0, 0.0]
        });
        [value[0], value[1]]
    }

    pub(crate) fn reach_pair(
        &mut self,
        prepare: impl FnOnce(&mut Vec<u64>) -> Option<()>,
        compute: impl FnOnce() -> [f64; 4],
    ) -> [f64; 4] {
        #[cfg(feature = "layout-profile")]
        let start = std::time::Instant::now();
        self.key.clear();
        let capacity = self.key.capacity();
        let prepared = prepare(&mut self.key);
        self.stats.key_buffer_growths += usize::from(self.key.capacity() > capacity);
        #[cfg(feature = "layout-profile")]
        {
            self.stats.key_ms += start.elapsed().as_secs_f64() * 1000.0;
        }
        let Some(()) = prepared else {
            self.stats.bypasses += 1;
            return compute();
        };
        let key = self.key.as_slice();
        self.stats.key_words += key.len();
        #[cfg(feature = "layout-profile")]
        let start = std::time::Instant::now();
        self.stats.probes += 1;
        // A current-generation hit is already retained. Avoid cloning its Arc
        // and searching the same map again to discover that it is present.
        if let Some(value) = self.next.entries.get(key) {
            self.stats.hits += 1;
            #[cfg(feature = "layout-profile")]
            {
                self.stats.lookup_ms += start.elapsed().as_secs_f64() * 1000.0;
            }
            return *value;
        }
        let found = {
            self.previous.as_ref().and_then(|p| {
                p.generations.iter().enumerate().find_map(|(i, g)| {
                    self.stats.probes += 1;
                    let found = g.entries.get_key_value(key);
                    if found.is_some() {
                        self.stats.generation_hits[i] += 1;
                    }
                    found
                })
            })
        };
        #[cfg(feature = "layout-profile")]
        {
            self.stats.lookup_ms += start.elapsed().as_secs_f64() * 1000.0;
        }
        let value = if let Some((_, value)) = found {
            self.stats.hits += 1;
            *value
        } else {
            self.stats.misses += 1;
            #[cfg(feature = "layout-profile")]
            let start = std::time::Instant::now();
            let value = compute();
            #[cfg(feature = "layout-profile")]
            {
                self.stats.compute_ms += start.elapsed().as_secs_f64() * 1000.0;
            }
            value
        };
        #[cfg(feature = "layout-profile")]
        let start = std::time::Instant::now();
        // Includes Arc header, value and a deliberately generous per-entry
        // allowance for BTree nodes. Keys are exact-sized Arc slices.
        let bytes = key.len() * 8 + 272;
        // The current-generation lookup above proved absence; no contains_key
        // traversal is needed before insertion.
        if self.next.bytes + bytes <= GENERATION_BYTES {
            let key = found.map_or_else(|| Arc::from(key), |(key, _)| Arc::clone(key));
            self.next.bytes += bytes;
            self.next.entries.insert(key, value);
        }
        #[cfg(feature = "layout-profile")]
        {
            self.stats.retain_ms += start.elapsed().as_secs_f64() * 1000.0;
        }
        value
    }

    pub(crate) fn finish(mut self) -> (Arc<LayoutReuse>, LayoutReuseStats) {
        let mut generations = Vec::with_capacity(GENERATIONS);
        generations.push(Arc::new(self.next));
        if let Some(previous) = self.previous {
            generations.extend(previous.generations.iter().take(GENERATIONS - 1).cloned());
        }
        let snapshot = Arc::new(LayoutReuse { generations });
        self.stats.bytes = snapshot.bytes();
        (snapshot, self.stats)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reach(build: &mut ReuseBuild, words: &[u64], compute: impl FnOnce() -> [f64; 2]) -> [f64; 2] {
        build.reach(
            |key| {
                key.extend_from_slice(words);
                Some(())
            },
            compute,
        )
    }

    #[test]
    fn both_direction_pairs_survive_generation_reuse() {
        let prepare = |key: &mut Vec<u64>| {
            key.extend([2, 17, 29]);
            Some(())
        };
        let expected = [1.0, 2.0, 3.0, 4.0];
        let mut build = ReuseBuild::new(None);
        assert_eq!(build.reach_pair(prepare, || expected), expected);
        let (snapshot, _) = build.finish();
        let mut build = ReuseBuild::new(Some(snapshot));
        assert_eq!(build.reach_pair(prepare, || panic!("both directions must hit")), expected);
        assert_eq!(build.stats.generation_hits, [1, 0, 0]);
        assert_eq!(build.stats.misses, 0);
    }

    #[test]
    fn scratch_reuse_keeps_full_bit_equality_and_unique_retention() {
        let mut build = ReuseBuild::new(None);
        let key = [1.0f64.to_bits(), 0.0f64.to_bits(), 7];
        assert_eq!(reach(&mut build, &key, || [1.0, 2.0]), [1.0, 2.0]);
        let bytes = build.next.bytes;
        assert_eq!(reach(&mut build, &key, || panic!("duplicate must hit")), [1.0, 2.0]);
        assert_eq!(build.next.bytes, bytes);
        let (snapshot, _) = build.finish();
        let mut build = ReuseBuild::new(Some(snapshot));
        for different in [[key[0] + 1, key[1], 7], [key[0], (-0.0f64).to_bits(), 7]] {
            assert_eq!(reach(&mut build, &different, || [3.0, 4.0]), [3.0, 4.0]);
        }
        // A shorter key after longer preparations must not include stale words.
        assert_eq!(reach(&mut build, &key[..2], || [5.0, 6.0]), [5.0, 6.0]);
        assert_eq!(reach(&mut build, &key, || panic!("previous generation must hit")), [1.0, 2.0]);
        assert_eq!(build.stats.misses, 3);
        assert_eq!(build.stats.generation_hits, [1, 0, 0]);
    }
}
