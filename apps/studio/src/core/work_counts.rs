//! Test-only work counters for the retained editor/persistence paths.

use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Counts {
    pub dirty: usize,
    pub output_settings: usize,
    pub referenced: usize,
    pub profile: usize,
    pub material: usize,
    pub style: usize,
    pub quantity: usize,
}

thread_local! {
    static COUNTS: Cell<Counts> = Cell::new(Counts::default());
}

pub(crate) fn record(f: impl FnOnce(&mut Counts)) {
    COUNTS.with(|c| {
        let mut value = c.get();
        f(&mut value);
        c.set(value);
    });
}

pub(crate) fn take() -> Counts {
    COUNTS.with(|c| c.replace(Counts::default()))
}
