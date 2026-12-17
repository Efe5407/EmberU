#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod api;
mod app;
mod icon;
mod model;
mod player;
mod resume;
mod store;
mod style;
mod ui;
include!("backdrop.rs");

use eframe::egui::*;
fn window_icon() -> IconData {
    let rgba = icon::pixels(64);
    IconData {
        rgba,
        width: 64,
        height: 64,
    }
}
fn main() -> anyhow::Result<()> {
    let local = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
    // Keep the library in place on upgrade, including existing portable installations.
    let legacy = local.join("ReTube");
    let root = if legacy.join("library.sqlite3").is_file() || legacy.join("settings.json").is_file()
    {
        legacy
    } else {
        local.join("Ember")
    };
    let db = store::Store::open(&root)?;
    let prefs = db.settings();
    let mut args = std::env::args().skip(1);
    let url = args.find(|a| a == "--watch").and_then(|_| args.next());
    let page = url
        .as_deref()
        .and_then(model::Page::parse)
        .unwrap_or_default();
    let viewport = ViewportBuilder::default()
        .with_icon(window_icon())
        .with_transparent(true)
        .with_maximized(prefs.maximized)
        .with_inner_size(prefs.size)
        .with_min_inner_size([820., 520.]);
    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Ember",
        options,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            style::setup(ctx, prefs.light);
            let mut app = app::App::new(ctx.clone(), db, prefs, window_backdrop(cc), page);
            if url.is_some_and(|s| model::Page::parse(&s).is_none()) {
                app.notify("Unsupported YouTube link")
            }
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| anyhow::anyhow!(e.to_string()))
}
