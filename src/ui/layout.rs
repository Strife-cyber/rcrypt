use eframe::egui::{self, CentralPanel, TopBottomPanel};
use super::app::RcryptApp;
use super::components;

pub fn render_main_layout(ctx: &egui::Context, app: &mut RcryptApp) {
    // En-tête avec titre
    TopBottomPanel::top("header").show(ctx, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            ui.heading(egui::RichText::new("🔐 RCrypt - Protection de fichiers").size(24.0));
            ui.add_space(5.0);
            ui.label(
                egui::RichText::new("Chiffrez et déchiffrez vos fichiers et dossiers en toute sécurité")
                    .small()
                    .color(egui::Color32::GRAY),
            );
            ui.add_space(10.0);
        });
    });

    // Panneau principal avec onglets
    CentralPanel::default().show(ctx, |ui| {
        ui.add_space(10.0);

        // Onglets
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal(|ui| {
                let encrypt_selected = app.active_tab == 0;
                let decrypt_selected = app.active_tab == 1;

                // Style des onglets
                let encrypt_style = if encrypt_selected {
                    egui::Button::new(
                        egui::RichText::new("🔒 Chiffrer")
                            .size(16.0)
                            .color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(50, 100, 200))
                } else {
                    egui::Button::new("🔒 Chiffrer")
                };

                let decrypt_style = if decrypt_selected {
                    egui::Button::new(
                        egui::RichText::new("🔓 Déchiffrer")
                            .size(16.0)
                            .color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(50, 100, 200))
                } else {
                    egui::Button::new("🔓 Déchiffrer")
                };

                if ui.add(encrypt_style).clicked() {
                    app.active_tab = 0;
                }

                if ui.add(decrypt_style).clicked() {
                    app.active_tab = 1;
                }
            });

            ui.add_space(20.0);
            ui.separator();
            ui.add_space(20.0);

            // Contenu selon l'onglet actif
            match app.active_tab {
                0 => {
                    components::render_encrypt_section(ui, app);
                }
                1 => {
                    components::render_decrypt_section(ui, app);
                }
                _ => {}
            }
        });
    });
}

