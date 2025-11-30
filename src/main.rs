mod ui;
mod crypt;
mod secure;
pub mod zip;
pub mod keys;
pub mod helpers;

use eframe::{App, egui};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("RCrypt - Protection de fichiers"),
        ..Default::default()
    };
    
    eframe::run_native(
        "RCrypt",
        options,
        Box::new(|cc| Ok(Box::new(ui::RcryptApp::new(cc)))),
    )
}
