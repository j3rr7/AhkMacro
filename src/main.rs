mod app;
mod keyboard;
mod listener;
mod player;
mod script;
mod state;

use app::AhkApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 600.0])
            .with_resizable(true),
        ..Default::default()
    };
    
    eframe::run_native(
        "AHK",
        options,
        Box::new(|cc| {
            let app = AhkApp::new(cc);
            Ok(Box::new(app) as Box<dyn eframe::App>)
        }),
    )
}