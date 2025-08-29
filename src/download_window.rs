use eframe::egui;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

use crate::components::dialogs::ScriptPickerDialog;
use crate::core::script_detector::{ScriptDetector, ScriptInfo};
use crate::downloader::Downloader;
use crate::events::{AppEvent, ToastLevel};
use crate::theme::{ContextExt, Icons};
use crate::utils::is_valid_url;

pub struct DownloadWindow {
    url: String,
    is_downloading: bool,
    event_sender: mpsc::UnboundedSender<AppEvent>,
    script_detector: ScriptDetector,
    script_picker_dialog: ScriptPickerDialog,
    detected_scripts: Vec<ScriptInfo>,
    selected_script: Option<ScriptInfo>,
    downloader: Downloader,
    settings: Arc<Mutex<crate::data::Settings>>,
}

impl DownloadWindow {
    pub fn new(
        event_sender: mpsc::UnboundedSender<AppEvent>, 
        settings: Arc<Mutex<crate::data::Settings>>
    ) -> Self {
        let script_detector = ScriptDetector::new().unwrap_or_else(|e| {
            eprintln!("Failed to initialize script detector: {}", e);
            ScriptDetector {
                scripts: Vec::new(),
            }
        });

        let downloader = Downloader::new(event_sender.clone()).expect("Failed to create downloader");

        Self {
            url: String::new(),
            is_downloading: false,
            event_sender,
            script_detector,
            script_picker_dialog: ScriptPickerDialog::default(),
            detected_scripts: Vec::new(),
            selected_script: None,
            downloader,
            settings,
        }
    }
}

impl eframe::App for DownloadWindow {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let tokens = ctx.icnx_tokens();
        let settings = self.settings.lock().unwrap().clone();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical(|ui| {
                ui.add_space(16.0);
                
                // Header
                ui.heading(format!("{} Add Download", Icons::DOWNLOAD));
                ui.separator();
                ui.add_space(12.0);

                // URL input section
                ui.horizontal(|ui| {
                    ui.label(format!("{} URL:", Icons::LINK));
                    let url_response = ui.text_edit_singleline(&mut self.url);

                    if url_response.changed() {
                        // Validate URL as user types
                        if !self.url.is_empty() && !is_valid_url(&self.url) {
                            ui.colored_label(
                                tokens.error_color,
                                format!("{} Invalid URL", Icons::ERROR),
                            );
                        } else if !self.url.is_empty() {
                            // Detect matching scripts for the URL
                            self.detected_scripts =
                                self.script_detector.detect_scripts_for_url(&self.url);
                            self.selected_script = None; // Reset selection when URL changes

                            // Show number of detected scripts
                            if !self.detected_scripts.is_empty() {
                                ui.colored_label(
                                    tokens.accent_color,
                                    format!(
                                        "🧩 {} script{} detected",
                                        self.detected_scripts.len(),
                                        if self.detected_scripts.len() == 1 {
                                            ""
                                        } else {
                                            "s"
                                        }
                                    ),
                                );
                            }
                        }
                    }
                });

                ui.add_space(12.0);

                // Script selection section - only show if scripts are detected
                if !self.detected_scripts.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{} Script:", Icons::SETTINGS));

                        if self.detected_scripts.len() == 1 {
                            // Auto-select single script
                            if self.selected_script.is_none() {
                                self.selected_script = Some(self.detected_scripts[0].clone());
                            }

                            if let Some(ref script) = self.selected_script {
                                ui.colored_label(
                                    tokens.text_primary,
                                    format!(
                                        "{} {} (v{})",
                                        script.icon.as_deref().unwrap_or("📄"),
                                        script.name,
                                        script.version
                                    ),
                                );

                                if ui.small_button("❌").clicked() {
                                    self.selected_script = None;
                                }
                            }
                        } else {
                            // Multiple scripts - show selection
                            if let Some(ref script) = self.selected_script {
                                ui.colored_label(
                                    tokens.text_primary,
                                    format!(
                                        "{} {} (v{})",
                                        script.icon.as_deref().unwrap_or("📄"),
                                        script.name,
                                        script.version
                                    ),
                                );

                                if ui.button("🔄 Change").clicked() {
                                    self.script_picker_dialog
                                        .open_for_url(self.url.clone(), self.detected_scripts.clone());
                                }

                                if ui.small_button("❌").clicked() {
                                    self.selected_script = None;
                                }
                            } else {
                                ui.colored_label(
                                    tokens.warning_color,
                                    format!("⚠ {} scripts available", self.detected_scripts.len()),
                                );

                                if ui.button("🧩 Choose Script").clicked() {
                                    self.script_picker_dialog
                                        .open_for_url(self.url.clone(), self.detected_scripts.clone());
                                }
                            }
                        }
                    });

                    ui.add_space(12.0);
                }

                // Save to section
                ui.horizontal(|ui| {
                    ui.label(format!("{} Save to:", Icons::FOLDER));
                    
                    // Display current directory from settings
                    let dir_display = settings.default_download_dir.to_string_lossy();
                    let truncated_dir = if dir_display.len() > 50 {
                        format!("...{}", &dir_display[dir_display.len() - 47..])
                    } else {
                        dir_display.to_string()
                    };
                    
                    ui.colored_label(tokens.text_primary, &truncated_dir);
                    
                    // Note about settings
                    ui.colored_label(
                        tokens.text_secondary,
                        "(Change in main app settings)"
                    );
                });

                ui.add_space(20.0);

                // Action buttons
                ui.horizontal(|ui| {
                    let can_download = !self.url.is_empty()
                        && is_valid_url(&self.url)
                        && !self.is_downloading;

                    if ui
                        .add_enabled(
                            can_download,
                            egui::Button::new(format!("{} Download", Icons::DOWNLOAD))
                                .min_size(egui::Vec2::new(100.0, 32.0)),
                        )
                        .clicked()
                    {
                        self.start_download(&settings);
                        
                        // Close window after starting download
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }

                    if ui.button("Cancel").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }

                    if self.is_downloading {
                        ui.spinner();
                        ui.label("Starting...");
                    }
                });

                ui.add_space(16.0);

                // Instructions
                ui.colored_label(
                    tokens.text_secondary,
                    "💡 Your download will appear in the main window's download list."
                );
            });
        });

        // Handle script picker dialog
        if let Some(selected_script) = self.script_picker_dialog.show(ctx, &tokens) {
            self.selected_script = Some(selected_script);
        }
    }
}

impl DownloadWindow {
    fn start_download(&mut self, settings: &crate::data::Settings) {
        if self.url.is_empty() {
            return;
        }

        self.is_downloading = true;

        // Send toast notification
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: "Download started".to_string(),
            level: ToastLevel::Info,
        });

        // Start the real download using std::thread to avoid runtime context issues
        let url = self.url.clone();
        let destination = settings.default_download_dir.clone();
        let sender = self.event_sender.clone();
        
        // Spawn the download task in a separate thread
        std::thread::spawn(move || {
            // Create a new tokio runtime for this thread
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async move {
                let downloader = Downloader::new(sender.clone()).unwrap();
                if let Err(e) = downloader.download(&url, &destination).await {
                    let _ = sender.send(AppEvent::DownloadFailed {
                        url: url.clone(),
                        error: e.to_string(),
                    });
                }
            });
        });

        // Clear URL after starting download
        self.url.clear();
        self.selected_script = None;
        self.detected_scripts.clear();
        self.is_downloading = false;
    }
}