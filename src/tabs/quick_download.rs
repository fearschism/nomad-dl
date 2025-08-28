use eframe::egui;
use std::collections::HashMap;
use tokio::sync::mpsc;

use crate::components::dialogs::ScriptPickerDialog;
use crate::core::script_detector::{ScriptDetector, ScriptInfo};
use crate::events::{AppEvent, DownloadProgress, ToastLevel};
use crate::theme::{ContextExt, Icons};
use crate::utils::{format_bytes, is_valid_url};

pub struct QuickDownloadTab {
    url: String,
    destination: String,
    is_downloading: bool,
    downloads: HashMap<String, DownloadProgress>,
    event_sender: mpsc::UnboundedSender<AppEvent>,
    script_detector: ScriptDetector,
    script_picker_dialog: ScriptPickerDialog,
    detected_scripts: Vec<ScriptInfo>,
    selected_script: Option<ScriptInfo>,
}

impl QuickDownloadTab {
    pub fn new(event_sender: mpsc::UnboundedSender<AppEvent>) -> Self {
        let script_detector = ScriptDetector::new().unwrap_or_else(|e| {
            eprintln!("Failed to initialize script detector: {}", e);
            // Create a fallback detector with no scripts
            ScriptDetector {
                scripts: Vec::new(),
            }
        });

        Self {
            url: String::new(),
            destination: String::new(),
            is_downloading: false,
            downloads: HashMap::new(),
            event_sender,
            script_detector,
            script_picker_dialog: ScriptPickerDialog::default(),
            detected_scripts: Vec::new(),
            selected_script: None,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let tokens = ctx.icnx_tokens();

        ui.vertical(|ui| {
            // Header section - fixed height
            ui.heading(format!("{} Quick Download", Icons::DOWNLOAD));
            ui.separator();

            // URL input section - fixed height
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
            }

            ui.horizontal(|ui| {
                ui.label(format!("{} Destination:", Icons::FOLDER));
                ui.text_edit_singleline(&mut self.destination);

                if ui.button(format!("{} Browse", Icons::FOLDER)).clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.destination = path.to_string_lossy().to_string();
                    }
                }
            });

            ui.horizontal(|ui| {
                let can_download = !self.url.is_empty()
                    && !self.destination.is_empty()
                    && is_valid_url(&self.url)
                    && !self.is_downloading;

                if ui
                    .add_enabled(
                        can_download,
                        egui::Button::new(format!("{} Download", Icons::DOWNLOAD)),
                    )
                    .clicked()
                {
                    self.start_download();
                }

                // Demo button for testing scrape statistics
                if ui.button("🧪 Demo Scrape Progress").clicked() {
                    self.demo_scrape_progress();
                }

                if self.is_downloading {
                    ui.spinner();
                    ui.label("Downloading...");
                }
            });

            ui.separator();

            // Active downloads section - takes remaining height
            if !self.downloads.is_empty() {
                ui.heading(format!("{} Active Downloads", Icons::LOADING));

                egui::ScrollArea::vertical()
                    .id_source("quick_download_active_downloads")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let downloads_clone: Vec<_> = self
                            .downloads
                            .iter()
                            .map(|(k, v)| (k.clone(), v.clone()))
                            .collect();
                        for (url, progress) in downloads_clone {
                            self.render_download_card(ui, &url, &progress);
                        }
                    });
            } else {
                // Center empty state message in remaining space
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(ui.available_width(), ui.available_height()),
                    egui::Layout::centered_and_justified(egui::Direction::TopDown),
                    |ui| {
                        ui.label(format!("{} No active downloads", Icons::INFO));
                        ui.label("Enter a URL above to start downloading");
                    },
                );
            }
        });

        // Handle script picker dialog
        if let Some(selected_script) = self.script_picker_dialog.show(ctx, &tokens) {
            self.selected_script = Some(selected_script);
        }
    }

    fn render_download_card(&mut self, ui: &mut egui::Ui, url: &str, progress: &DownloadProgress) {
        let tokens = ui.ctx().icnx_tokens();

        // Modern minimal card with subtle border and clean spacing
        let card_frame = egui::Frame::none()
            .fill(tokens.panel_bg)
            .stroke(egui::Stroke::new(1.0, tokens.border_primary))
            .rounding(tokens.panel_corner_radius)
            .inner_margin(tokens.panel_margin);

        card_frame.show(ui, |ui| {
            ui.vertical(|ui| {
                // Top row: Filename and control buttons
                ui.horizontal(|ui| {
                    ui.add_space(2.0);

                    // Filename with subtle truncation
                    let filename = if progress.filename.len() > 50 {
                        format!("{}...", &progress.filename[..47])
                    } else {
                        progress.filename.clone()
                    };

                    ui.colored_label(tokens.text_primary, &filename);

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Close button
                        if ui.small_button(Icons::CLOSE).clicked() {
                            self.cancel_download(url.to_string());
                        }

                        // Pause/Resume button
                        if progress.paused {
                            if ui.small_button(Icons::PLAY).clicked() {
                                self.resume_download(url.to_string());
                            }
                        } else {
                            if ui.small_button(Icons::PAUSE).clicked() {
                                self.pause_download(url.to_string());
                            }
                        }
                    });
                });

                ui.add_space(6.0);

                // Compact progress bar (smaller height)
                let progress_fraction = progress.progress.clamp(0.0, 1.0);
                let progress_bar_color = if progress.paused {
                    tokens.warning_color // Orange/yellow when paused
                } else {
                    tokens.accent_color
                };

                let progress_bar = egui::ProgressBar::new(progress_fraction)
                    .desired_height(8.0) // Smaller progress bar
                    .fill(progress_bar_color)
                    .show_percentage();

                ui.add(progress_bar);

                ui.add_space(8.0);

                // Status indicator and stats row
                ui.horizontal(|ui| {
                    ui.add_space(2.0);

                    // Paused status indicator
                    if progress.paused {
                        ui.colored_label(tokens.warning_color, format!("{} Paused", Icons::PAUSE));
                        ui.separator();
                    }

                    // Download speed (only if not paused)
                    if !progress.paused && progress.speed > 0.0 {
                        ui.colored_label(
                            tokens.text_secondary,
                            format!("🚀 {}/s", format_bytes(progress.speed as u64)),
                        );
                        ui.separator();
                    }

                    // Total size
                    if let Some(total) = progress.total {
                        ui.colored_label(
                            tokens.text_secondary,
                            format!("📦 {}", format_bytes(total)),
                        );
                        ui.separator();
                    }

                    // Scrape statistics (if available)
                    if let Some(total_items) = progress.total_items {
                        ui.colored_label(
                            tokens.text_secondary,
                            format!("📊 {} items", total_items),
                        );

                        if let Some(failed) = progress.failed_items {
                            if failed > 0 {
                                ui.colored_label(tokens.error_color, format!("❌ {}", failed));
                            }
                        }

                        if let Some(skipped) = progress.skipped_items {
                            if skipped > 0 {
                                ui.colored_label(tokens.warning_color, format!("⏭ {}", skipped));
                            }
                        }
                    }

                    // Show URL in a subtle way on the right
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let truncated_url = if url.len() > 40 {
                            format!("...{}", &url[url.len() - 37..])
                        } else {
                            url.to_string()
                        };

                        ui.colored_label(tokens.text_tertiary, truncated_url);
                    });
                });
            });
        });

        ui.add_space(8.0); // Spacing between cards
    }

    fn demo_scrape_progress(&mut self) {
        // Create a demo download with scrape statistics
        let demo_progress = DownloadProgress {
            progress: 0.65,          // 65% complete
            downloaded: 8_500_000,   // 8.5 MB downloaded
            total: Some(13_000_000), // 13 MB total
            speed: 2_400_000.0,      // 2.4 MB/s
            eta: Some(2),            // 2 seconds remaining
            status: "Downloading".to_string(),
            url: "https://example.com/gallery".to_string(),
            filename: "gallery_images.zip".to_string(),
            error: None,
            paused: false,          // Not paused
            total_items: Some(47),  // 47 total items scraped
            failed_items: Some(3),  // 3 failed downloads
            skipped_items: Some(8), // 8 duplicates skipped
        };

        self.downloads
            .insert(demo_progress.url.clone(), demo_progress);
    }

    fn start_download(&mut self) {
        if self.url.is_empty() || self.destination.is_empty() {
            return;
        }

        self.is_downloading = true;

        // Create initial progress entry
        let progress = DownloadProgress {
            progress: 0.0,
            downloaded: 0,
            total: None,
            speed: 0.0,
            eta: None,
            status: "Starting".to_string(),
            url: self.url.clone(),
            filename: self.url.split('/').last().unwrap_or("download").to_string(),
            error: None,
            paused: false,
            total_items: None,
            failed_items: None,
            skipped_items: None,
        };

        self.downloads.insert(self.url.clone(), progress);

        // Send event to start actual download
        // TODO: Implement actual download logic
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: "Download started (mock)".to_string(),
            level: ToastLevel::Info,
        });

        // For now, simulate download completion using std::thread instead of tokio
        let url = self.url.clone();
        let sender = self.event_sender.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(2));
            let _ = sender.send(AppEvent::DownloadComplete {
                url,
                path: std::path::PathBuf::from("/mock/path"),
            });
        });

        // Clear inputs
        self.url.clear();
        self.is_downloading = false;
    }

    fn cancel_download(&mut self, url: String) {
        self.downloads.remove(&url);
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: "Download cancelled".to_string(),
            level: ToastLevel::Warning,
        });
    }

    fn pause_download(&mut self, url: String) {
        if let Some(progress) = self.downloads.get_mut(&url) {
            progress.paused = true;
            progress.status = "Paused".to_string();
            progress.speed = 0.0; // Clear speed when paused
        }

        let _ = self
            .event_sender
            .send(AppEvent::DownloadPaused { url: url.clone() });
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: "Download paused".to_string(),
            level: ToastLevel::Info,
        });
    }

    fn resume_download(&mut self, url: String) {
        if let Some(progress) = self.downloads.get_mut(&url) {
            progress.paused = false;
            progress.status = "Downloading".to_string();
        }

        let _ = self
            .event_sender
            .send(AppEvent::DownloadResumed { url: url.clone() });
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: "Download resumed".to_string(),
            level: ToastLevel::Info,
        });
    }

    pub fn update_progress(&mut self, url: String, progress: DownloadProgress) {
        self.downloads.insert(url, progress);
    }

    pub fn handle_download_complete(&mut self, url: String, _path: std::path::PathBuf) {
        self.downloads.remove(&url);
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: "Download completed!".to_string(),
            level: ToastLevel::Success,
        });
    }

    pub fn handle_download_failed(&mut self, url: String, error: String) {
        self.downloads.remove(&url);
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: format!("Download failed: {}", error),
            level: ToastLevel::Error,
        });
    }

    pub fn handle_download_paused(&mut self, url: String) {
        if let Some(progress) = self.downloads.get_mut(&url) {
            progress.paused = true;
            progress.status = "Paused".to_string();
            progress.speed = 0.0;
        }
    }

    pub fn handle_download_resumed(&mut self, url: String) {
        if let Some(progress) = self.downloads.get_mut(&url) {
            progress.paused = false;
            progress.status = "Downloading".to_string();
        }
    }
}
