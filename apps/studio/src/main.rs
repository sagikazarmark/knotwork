//! Launches Knotwork Studio: `dx serve --platform web` / `--platform desktop`, or
//! `cargo run -p knotwork-studio` for the desktop build.

fn main() {
    // Dioxus's default INFO web subscriber records a User Timing span for
    // every memo recomputation, even in production. Keep warning/error logs
    // in release, and retain the default detailed diagnostics in development.
    #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
    let _ = dioxus::logger::init(dioxus::logger::tracing::Level::WARN);
    #[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
    {
        use dioxus::desktop::{Config, LogicalSize, WindowBuilder, icon_from_memory};
        let icon = icon_from_memory(include_bytes!("../bundle/icons/knot-128.png")).expect("bundled Studio icon");
        let window = WindowBuilder::new()
            .with_title("Knotwork Studio")
            .with_window_icon(Some(icon))
            .with_inner_size(LogicalSize::new(1280.0, 800.0))
            .with_min_inner_size(LogicalSize::new(1024.0, 700.0));
        dioxus::LaunchBuilder::desktop().with_cfg(Config::new().with_window(window)).launch(knotwork_studio::ui::App);
    }
    #[cfg(not(all(feature = "desktop", not(target_arch = "wasm32"))))]
    dioxus::launch(knotwork_studio::ui::App);
}
