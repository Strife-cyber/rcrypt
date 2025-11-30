use eframe::{egui, App};
use std::path::Path;
use std::sync::mpsc;
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;
use super::{components, layout};

// État de l'opération en cours
#[derive(Clone, PartialEq)]
pub enum OperationState {
    Idle,
    InProgress { progress: f32, message: String },
    Success { message: String },
    Error { message: String },
}

// Type d'élément à sécuriser
#[derive(Clone, PartialEq)]
pub enum SecureType {
    File,
    Folder,
}

pub struct RcryptApp {
    // Onglet actif
    pub active_tab: usize,

    // Section Encrypt
    pub encrypt_path: String,
    pub encrypt_password: String,
    pub encrypt_password_visible: bool,
    pub encrypt_type: SecureType,
    pub encrypt_use_compression: bool,
    pub encrypt_state: OperationState,

    // Section Decrypt
    pub decrypt_path: String,
    pub decrypt_password: String,
    pub decrypt_password_visible: bool,
    pub decrypt_destination: String,
    pub decrypt_state: OperationState,

    // Runtime Tokio pour les opérations asynchrones
    runtime: Runtime,
    
    // Canal pour recevoir les mises à jour de progression
    progress_receiver: Option<mpsc::Receiver<(f32, String)>>,
    progress_handle: Option<JoinHandle<Result<(), anyhow::Error>>>,
}

impl RcryptApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let runtime = Runtime::new().expect("Failed to create Tokio runtime");

        Self {
            active_tab: 0,
            encrypt_path: String::new(),
            encrypt_password: String::new(),
            encrypt_password_visible: false,
            encrypt_type: SecureType::Folder,
            encrypt_use_compression: true,
            encrypt_state: OperationState::Idle,
            decrypt_path: String::new(),
            decrypt_password: String::new(),
            decrypt_password_visible: false,
            decrypt_destination: String::new(),
            decrypt_state: OperationState::Idle,
            runtime,
            progress_receiver: None,
            progress_handle: None,
        }
    }

    fn check_operation_status(&mut self, ctx: &egui::Context) {
        // Vérifier les mises à jour de progression
        if let Some(receiver) = &self.progress_receiver {
            while let Ok((progress, message)) = receiver.try_recv() {
                if self.active_tab == 0 {
                    self.encrypt_state = OperationState::InProgress {
                        progress,
                        message: message.clone(),
                    };
                } else {
                    self.decrypt_state = OperationState::InProgress {
                        progress,
                        message: message.clone(),
                    };
                }
                ctx.request_repaint();
            }
        }

        // Vérifier si l'opération est terminée
        if let Some(handle) = &self.progress_handle {
            if handle.is_finished() {
                let handle = self.progress_handle.take().unwrap();
                let result = self.runtime.block_on(async {
                    handle.await
                });

                if let Ok(Ok(())) = result {
                    if self.active_tab == 0 {
                        self.encrypt_state = OperationState::Success {
                            message: "Chiffrement réussi !".to_string(),
                        };
                    } else {
                        self.decrypt_state = OperationState::Success {
                            message: format!("Déchiffré vers : {}", self.decrypt_destination),
                        };
                    }
                } else if let Ok(Err(e)) = result {
                    if self.active_tab == 0 {
                        self.encrypt_state = OperationState::Error {
                            message: format!("Erreur : {}", e),
                        };
                    } else {
                        self.decrypt_state = OperationState::Error {
                            message: format!("Erreur : {}", e),
                        };
                    }
                }

                self.progress_receiver = None;
                ctx.request_repaint();
            }
        }
    }

    pub fn start_encrypt_operation(&mut self) {
        if self.encrypt_path.is_empty() || self.encrypt_password.is_empty() {
            self.encrypt_state = OperationState::Error {
                message: "Veuillez remplir tous les champs".to_string(),
            };
            return;
        }

        let path = Path::new(&self.encrypt_path);
        if !path.exists() {
            self.encrypt_state = OperationState::Error {
                message: "Le chemin spécifié n'existe pas".to_string(),
            };
            return;
        }

        let encrypt_path = self.encrypt_path.clone();
        let password = self.encrypt_password.clone();
        let is_file = path.is_file();
        let use_compression = self.encrypt_use_compression;
        let encrypt_type = if is_file {
            SecureType::File
        } else {
            SecureType::Folder
        };

        self.encrypt_type = encrypt_type.clone();
        self.encrypt_state = OperationState::InProgress {
            progress: 0.0,
            message: "Démarrage...".to_string(),
        };

        let (tx, rx) = mpsc::channel();
        self.progress_receiver = Some(rx);

        let tx_clone = tx.clone();
        let handle = self.runtime.spawn(async move {
            let result = if is_file {
                crate::secure::secure_file_with_progress_and_compression(&encrypt_path, &password, Some(tx_clone), use_compression)
            } else {
                crate::secure::secure_folder_with_progress_and_compression(&encrypt_path, &password, Some(tx_clone), use_compression)
            };
            result
        });

        self.progress_handle = Some(handle);
    }

    pub fn start_decrypt_operation(&mut self) {
        if self.decrypt_path.is_empty() || self.decrypt_password.is_empty() {
            self.decrypt_state = OperationState::Error {
                message: "Veuillez remplir tous les champs".to_string(),
            };
            return;
        }

        let path = Path::new(&self.decrypt_path);
        if !path.exists() {
            self.decrypt_state = OperationState::Error {
                message: "Le fichier chiffré n'existe pas".to_string(),
            };
            return;
        }

        let decrypt_path = self.decrypt_path.clone();
        let password = self.decrypt_password.clone();
        let destination = if self.decrypt_destination.is_empty() {
            decrypt_path.replace(".enc", "_decrypted")
        } else {
            self.decrypt_destination.clone()
        };

        self.decrypt_state = OperationState::InProgress {
            progress: 0.0,
            message: "Démarrage...".to_string(),
        };

        let (tx, rx) = mpsc::channel();
        self.progress_receiver = Some(rx);

        let tx_clone = tx.clone();
        let handle = self.runtime.spawn(async move {
            let result = crate::secure::remove_security_with_progress(&decrypt_path, &password, &destination, Some(tx_clone));
            result
        });

        self.progress_handle = Some(handle);
    }
}

impl App for RcryptApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Vérifier l'état des opérations asynchrones
        self.check_operation_status(ctx);

        // Layout principal
        layout::render_main_layout(ctx, self);
    }
}

