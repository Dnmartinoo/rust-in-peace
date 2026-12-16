use eframe::egui;
mod app;
mod client;
pub mod components;
mod data_handler;
mod definition;
mod font;
mod states;
mod login;
mod modal_buttons;
mod table_utils;

use font::setup_of_fonts;

fn main() {
    let opciones = eframe::NativeOptions::default();
    let _run_eframe = eframe::run_native(
        "Rust In Peace - Workflow Manager ",
        opciones,
        Box::new(|cc| {
            setup_of_fonts(&cc.egui_ctx);
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(app::Application::new()))
        }),
    );
}
