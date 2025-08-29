use eframe::egui;

mod app;
mod components;
mod download_window;
mod downloader;
mod events;
mod tabs;
mod theme;
mod utils;

// Reuse existing modules from original codebase (egui-adapted versions)
mod core {
    pub mod model;
    pub mod runtime;
    pub mod script_detector;
}

mod data;

fn main() -> Result<(), eframe::Error> {
    env_logger::init(); // Log to stderr (if you want logs).

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_icon(
                // Try to load icon, fallback to default if not found
                eframe::icon_data::from_png_bytes(&include_bytes!("../icons/icon.png")[..])
                    .unwrap_or_default(),
            ),
        ..Default::default()
    };

    eframe::run_native(
        "ICNX",
        options,
        Box::new(|cc| {
            // This gives us image support:
            egui_extras::install_image_loaders(&cc.egui_ctx);

            // Apply ICNX theme
            theme::apply_theme(&cc.egui_ctx);

            Ok(Box::new(app::IcnxApp::new(cc)))
        }),
    )
}
