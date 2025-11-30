use eframe::egui::{self, RichText, Color32};
use std::path::Path;
use super::app::{RcryptApp, OperationState, SecureType};

// Afficher un champ de chemin avec bouton de navigation
pub fn path_input(
    ui: &mut egui::Ui,
    label: &str,
    path: &mut String,
    is_file: bool,
    filter: Option<&str>,
) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.text_edit_singleline(path);
        
        if ui.button("📁 Parcourir").clicked() {
            let dialog = if is_file {
                let mut dialog = rfd::FileDialog::new();
                if let Some(ext) = filter {
                    dialog = dialog.add_filter("Fichiers", &[ext]);
                }
                dialog.pick_file()
            } else {
                rfd::FileDialog::new().pick_folder()
            };

            if let Some(selected_path) = dialog {
                *path = selected_path.to_string_lossy().to_string();
            }
        }
    });

    // Afficher la taille du fichier/dossier si le chemin existe
    if !path.is_empty() {
        let path_obj = Path::new(path);
        if path_obj.exists() {
            let size_info = if path_obj.is_file() {
                if let Ok(metadata) = std::fs::metadata(path_obj) {
                    format_size(metadata.len())
                } else {
                    String::new()
                }
            } else {
                // Pour les dossiers, on pourrait calculer la taille totale
                // mais c'est coûteux, donc on affiche juste qu'il existe
                "Dossier".to_string()
            };

            if !size_info.is_empty() {
                ui.label(
                    RichText::new(format!("Taille : {}", size_info))
                        .small()
                        .color(Color32::GRAY),
                );
            }
        }
    }
}

// Afficher un champ de mot de passe avec toggle de visibilité
pub fn password_input(
    ui: &mut egui::Ui,
    label: &str,
    password: &mut String,
    visible: &mut bool,
) {
    ui.horizontal(|ui| {
        ui.label(label);
        
        let response = if *visible {
            ui.text_edit_singleline(password)
        } else {
            ui.add(egui::TextEdit::singleline(password).password(true))
        };

        // Bouton pour toggle la visibilité
        let button_text = if *visible { "👁️" } else { "👁️‍🗨️" };
        if ui.button(button_text).clicked() {
            *visible = !*visible;
        }
    });
}

// Afficher l'état de l'opération avec barre de progression
pub fn operation_status(ui: &mut egui::Ui, state: &OperationState) {
    match state {
        OperationState::Idle => {
            // Ne rien afficher quand idle
        }
        OperationState::InProgress { progress, message } => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(message);
            });
            ui.add(egui::ProgressBar::new(*progress).show_percentage());
        }
        OperationState::Success { message } => {
            ui.horizontal(|ui| {
                ui.label(RichText::new("✅").size(20.0));
                ui.label(RichText::new(message).color(Color32::from_rgb(0, 200, 0)));
            });
        }
        OperationState::Error { message } => {
            ui.horizontal(|ui| {
                ui.label(RichText::new("❌").size(20.0));
                ui.label(RichText::new(message).color(Color32::from_rgb(200, 0, 0)));
            });
        }
    }
}

// Section d'encryption
pub fn render_encrypt_section(ui: &mut egui::Ui, app: &mut RcryptApp) {
    ui.heading("🔒 Chiffrer un fichier ou dossier");

    ui.add_space(10.0);

    // Sélecteur de type
    ui.horizontal(|ui| {
        ui.label("Type :");
        ui.radio_value(&mut app.encrypt_type, SecureType::File, "Fichier");
        ui.radio_value(&mut app.encrypt_type, SecureType::Folder, "Dossier");
    });

    ui.add_space(5.0);

    // Option de compression
    ui.checkbox(&mut app.encrypt_use_compression, "Utiliser la compression ZIP");
    if app.encrypt_use_compression {
        ui.label(
            egui::RichText::new("(Réduit la taille du fichier, mais prend plus de temps)")
                .small()
                .color(egui::Color32::GRAY),
        );
    } else {
        ui.label(
            egui::RichText::new("(Plus rapide, mais fichier plus volumineux)")
                .small()
                .color(egui::Color32::GRAY),
        );
    }

    ui.add_space(5.0);

    // Sélecteur de chemin
    let is_file = app.encrypt_type == SecureType::File;
    path_input(
        ui,
        if is_file { "Fichier à chiffrer :" } else { "Dossier à chiffrer :" },
        &mut app.encrypt_path,
        is_file,
        None,
    );

    ui.add_space(5.0);

    // Champ mot de passe
    password_input(
        ui,
        "Mot de passe :",
        &mut app.encrypt_password,
        &mut app.encrypt_password_visible,
    );

    ui.add_space(10.0);

    // Bouton d'encryption
    let is_processing = matches!(app.encrypt_state, OperationState::InProgress { .. });
    ui.set_enabled(!is_processing);
    
    if ui.button(RichText::new("🔐 Chiffrer").size(16.0)).clicked() {
        app.start_encrypt_operation();
    }

    ui.set_enabled(true);

    ui.add_space(10.0);

    // État de l'opération
    operation_status(ui, &app.encrypt_state);
}

// Section de décryption
pub fn render_decrypt_section(ui: &mut egui::Ui, app: &mut RcryptApp) {
    ui.heading("🔓 Déchiffrer un fichier");

    ui.add_space(10.0);

    // Sélecteur de fichier chiffré
    path_input(
        ui,
        "Fichier chiffré (.enc) :",
        &mut app.decrypt_path,
        true,
        Some("enc"),
    );

    ui.add_space(5.0);

    // Champ mot de passe
    password_input(
        ui,
        "Mot de passe :",
        &mut app.decrypt_password,
        &mut app.decrypt_password_visible,
    );

    ui.add_space(5.0);

    // Sélecteur de destination
    ui.horizontal(|ui| {
        ui.label("Destination :");
        ui.text_edit_singleline(&mut app.decrypt_destination);
        
        if ui.button("📁 Parcourir").clicked() {
            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                app.decrypt_destination = path.to_string_lossy().to_string();
            }
        }
    });

    ui.label(
        egui::RichText::new("(Laisser vide pour utiliser le dossier par défaut)")
            .small()
            .color(Color32::GRAY),
    );

    ui.add_space(10.0);

    // Bouton de décryption
    let is_processing = matches!(app.decrypt_state, OperationState::InProgress { .. });
    ui.set_enabled(!is_processing);
    
    if ui.button(RichText::new("🔓 Déchiffrer").size(16.0)).clicked() {
        app.start_decrypt_operation();
    }

    ui.set_enabled(true);

    ui.add_space(10.0);

    // État de l'opération
    operation_status(ui, &app.decrypt_state);
}

// Formater la taille en format lisible
fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{} {}", size as u64, UNITS[unit_index])
    } else {
        format!("{:.2} {}", size, UNITS[unit_index])
    }
}

