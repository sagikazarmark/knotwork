---
status: accepted
---
# Use the daisyUI registry for editor buttons and controlled toggles

The [original trial](../archive/spike-tailwind-daisyui.md) found competing focus
handlers in composite widgets. A single native button has a narrower contract.
Use `Button` for actions and `Toggle` for binary modes such as Global flip,
Capsule mirror and Underlay adjustment. Pass the session value as
`pressed: Some(value)` so Undo and changes from another control also update
`aria-pressed`. daisyUI 5.8.3 styles that attribute directly.

`Toggle` restores focus to its button after activation. Playback instead uses
`Button` with `aria_pressed` because opening it moves focus to the stage.
Studio retains its own toolbar navigation, menus and modal focus management
([ADR 0009](0009-tailwind-daisyui-styling.md)). The Settings switches remain
native checkbox inputs with daisyUI's `toggle` class.

## Updating

The registry copies Rust sources into `src/components`, already scanned by
Tailwind. From `apps/studio`, reproduce the installed components with:

```sh
dx components add button toggle --force \
  --git https://github.com/sagikazarmark/dioxus-daisyui-components.git \
  --rev c96d8371c1b8e63e4f001d82fb1f7bd1a4ec5615
cargo fmt -p knotwork-studio
```

Keep the registry's `dioxus-primitives` revision (`8db95e8d`) in Cargo.toml
and forward its `web` feature. Primitives main targets Dioxus 0.8 alpha while
Studio uses 0.7. On updates, check the registry's minimum daisyUI version,
run `cargo deny check`, and verify the CSS filters with `input-toggle.test.ts`
and `css-input-toggle.ts`. Exercise Resize and Global flip in the desktop
WebView and use `border.ts`, `touch.ts` and `studio_analysis.ts` for browser
coverage of mirror/Undo, underlay editing and Playback focus.
