//! Shared card and page styles for Learn, corpus and Pattern-pack surfaces.
//! Template selection lives in `new_document`'s unified chooser.

/// A filter chip on the page, following the editor toolbar's convention.
pub fn pressed_class(on: bool) -> &'static str {
    if on { "btn btn-sm btn-primary btn-active" } else { "btn btn-sm btn-outline" }
}

/// A secondary button directly on a page: outlined to remain visible on base-200.
pub const PAGE_BTN: &str = "btn btn-sm btn-outline";
/// One column per 14 rem, shrinking to fit narrow viewports.
pub const GRID: &str = "grid grid-cols-[repeat(auto-fill,minmax(min(14rem,100%),1fr))] gap-3 list-none p-0 my-3";
/// One lesson, exercise or corpus card.
pub const CARD: &str = "card card-border border-knot-border bg-base-100";
/// Keep text at the top and actions (`mt-auto`) at the bottom of stretched cards.
pub const BODY: &str = "card-body p-3 gap-2 [&>p]:grow-0";
/// A page section heading.
pub const H2: &str = "text-lg font-semibold mt-6 mb-2";
/// A secondary note under a heading.
pub const NOTE: &str = "text-sm text-knot-muted my-1";
