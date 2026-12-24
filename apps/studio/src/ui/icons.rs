//! Decorative icons are labelled by their surrounding controls.

use dioxus::prelude::*;
use dioxus_icons::{IconProps, lucide};

use crate::core::grid_tool::Tool;

pub(super) fn icon_props() -> IconProps {
    IconProps {
        size: 18.into(),
        attributes: vec![
            Attribute::new("class", "studio-icon", None, false),
            Attribute::new("aria-hidden", "true", None, false),
            Attribute::new("focusable", "false", None, false),
        ],
    }
}

pub(super) fn tool_icon(tool: Tool) -> Element {
    match tool {
        Tool::Break => rsx! { BreakIcon {} },
        Tool::MaskPaint => rsx! { lucide::Paintbrush { ..icon_props() } },
        Tool::MaskFlood => rsx! { lucide::PaintBucket { ..icon_props() } },
        Tool::Select => rsx! { lucide::MousePointer2 { ..icon_props() } },
        Tool::Pan => rsx! { lucide::Hand { ..icon_props() } },
        Tool::Measure => rsx! { lucide::Ruler { ..icon_props() } },
        Tool::AddVertex => rsx! { lucide::Plus { ..icon_props() } },
        Tool::EdgeChain => rsx! { lucide::Spline { ..icon_props() } },
        Tool::EdgeState | Tool::Flip => rsx! { EdgeIcon {} },
        Tool::MoveVertex => rsx! { lucide::Move { ..icon_props() } },
        Tool::Pin => rsx! { lucide::Pin { ..icon_props() } },
        Tool::Cut => rsx! { lucide::Scissors { ..icon_props() } },
    }
}

#[component]
fn BreakIcon() -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_linecap: "round", stroke_linejoin: "round",
            ..icon_props().attributes,
            path { d: "M4 5h6v6H4zm10 8h6v6h-6zM14 5h6M4 19h6" }
        }
    }
}

#[component]
fn EdgeIcon() -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_linecap: "round", stroke_linejoin: "round",
            ..icon_props().attributes,
            path { d: "M4 4l16 16M4 20l5-5m6-6 5-5M9 4h6" }
        }
    }
}

#[component]
pub(super) fn KnotLogo() -> Element {
    rsx! { img { class: "knot-logo", src: asset!("/public/icons/knot-small.svg"), width: "32", height: "32", alt: "" } }
}
