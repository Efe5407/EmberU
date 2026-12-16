#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod api;
mod app;
mod model;
mod player;
mod store;
mod style;
mod ui;
include!("backdrop.rs");

use eframe::egui::*;
fn window_icon() -> IconData {
    let mut rgba = Vec::with_capacity(64 * 64 * 4);
    for y in 0..64i32 {
        for x in 0..64i32 {
            let dx = (x - x.clamp(18, 45)).abs();
            let dy = (y - y.clamp(18, 45)).abs();
            let pixel = if dx * dx + dy * dy > 18 * 18 {
                [0, 0, 0, 0]
            } else if x >= 24 && (y - 32).abs() * 5 <= (48 - x) * 3 {
                [28, 32, 38, 255]
            } else {
                style::ACCENT.to_array()
            };
            rgba.extend(pixel);
        }
    }
    IconData {
        rgba,
        width: 64,
        height: 64,
    }
}
fn main() -> anyhow::Result<()> {
    let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("ReTube");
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
        "ReTube",
        options,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            style::setup(ctx);
            ctx.send_viewport_cmd(ViewportCommand::SetTheme(SystemTheme::Dark));
            let mut app = app::App::new(ctx.clone(), db, prefs, window_backdrop(cc), page);
            if url.is_some_and(|s| model::Page::parse(&s).is_none()) {
                app.notify("Unsupported YouTube link")
            }
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| anyhow::anyhow!(e.to_string()))
}
