#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod document;
mod file_operations;
mod word_counter;

use app::BlockoApp;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Lorkhan Blocko")
            .with_inner_size([960.0, 640.0])
            .with_maximized(true)
            .with_min_inner_size([520.0, 360.0]),
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Lorkhan Blocko",
        options,
        Box::new(|cc| Ok(Box::new(BlockoApp::new(cc)))),
    )
}
