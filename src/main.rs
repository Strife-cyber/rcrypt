mod crypt;
mod secure;
pub mod zip;
pub mod keys;
pub mod helpers;

use eframe::{egui, epi};

struct AppState {
    folder_path: String,
    enc_file_path: String,
    password: String,
    status: String,
}

impl epi::App for AppState {
    fn name(&self) -> &str {
        "Folder Protector"
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut epi::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Folder Encryption Tool");

            // Encrypt Section
            ui.horizontal(|ui| {
                ui.label("Folder to encrypt:");
                ui.text_edit_singleline(&mut self.folder_path);
                if ui.button("Browse").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.folder_path = path.to_string_lossy().to_string();
                    }
                }
            });

            ui.horizontal(|ui| {
                ui.label("Password:");
                ui.text_edit_singleline(&mut self.password);
            });

            if ui.button("Encrypt").clicked() {
                match secure::secure_folder(&self.folder_path, &self.password) {
                    Ok(_) => self.status = "Encryption successful!".to_string(),
                    Err(e) => self.status = format!("Error: {:?}", e),
                }
            }

            ui.separator();

            // Decrypt Section
            ui.horizontal(|ui| {
                ui.label("Encrypted file:");
                ui.text_edit_singleline(&mut self.enc_file_path);
                if ui.button("Browse").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_file() {
                        self.enc_file_path = path.to_string_lossy().to_string();
                    }
                }
            });

            ui.horizontal(|ui| {
                ui.label("Password:");
                ui.text_edit_singleline(&mut self.password);
            });

            if ui.button("Decrypt").clicked() {
                let out_folder = self.enc_file_path.replace(".enc", "_decrypted");
                match secure::remove_security(&self.enc_file_path, &self.password, &out_folder) {
                    Ok(_) => self.status = format!("Decrypted to {}", out_folder),
                    Err(e) => self.status = format!("Error: {:?}", e),
                }
            }

            ui.separator();
            ui.label(&self.status);
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Folder Protector",
        options,
        Box::new(|_cc| Box::new(AppState {
            folder_path: "".into(),
            enc_file_path: "".into(),
            password: "".into(),
            status: "".into(),
        })),
    )
}
