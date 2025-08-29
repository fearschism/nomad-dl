use eframe::egui;
use std::collections::HashMap;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use tokio::sync::mpsc;

use crate::components::dialogs::{TestDialog, TestType, ScriptPickerDialog};
use crate::core::script_detector::{ScriptDetector, ScriptInfo};
use crate::downloader::Downloader;
use crate::events::{AppEvent, DownloadProgress, ToastLevel};
use crate::theme::{ContextExt, Icons};
use crate::utils::{format_bytes, is_valid_url};

pub struct QuickDownloadTab {
    downloads: HashMap<String, DownloadProgress>,
    event_sender: mpsc::UnboundedSender<AppEvent>,
    test_dialog: TestDialog,
    // Thread control for stress tests
    active_threads: HashMap<String, (Arc<AtomicBool>, Arc<AtomicBool>)>, // (paused_flag, cancelled_flag)
    downloader: Downloader,
    
    // Modal dialog for adding downloads
    show_add_dialog: bool,
    dialog_url: String,
    dialog_is_downloading: bool,
    script_detector: ScriptDetector,
    script_picker_dialog: ScriptPickerDialog,
    detected_scripts: Vec<ScriptInfo>,
    selected_script: Option<ScriptInfo>,
}

impl QuickDownloadTab {
    pub fn new(event_sender: mpsc::UnboundedSender<AppEvent>) -> Self {
        let downloader = Downloader::new(event_sender.clone()).expect("Failed to create downloader");

        let script_detector = ScriptDetector::new().unwrap_or_else(|e| {
            eprintln!("Failed to initialize script detector: {}", e);
            ScriptDetector {
                scripts: Vec::new(),
            }
        });

        Self {
            downloads: HashMap::new(),
            event_sender,
            test_dialog: TestDialog::default(),
            active_threads: HashMap::new(),
            downloader,
            show_add_dialog: false,
            dialog_url: String::new(),
            dialog_is_downloading: false,
            script_detector,
            script_picker_dialog: ScriptPickerDialog::default(),
            detected_scripts: Vec::new(),
            selected_script: None,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, settings: &crate::data::Settings, navigate_to_settings: &mut bool) {
        let tokens = ctx.icnx_tokens();

        ui.vertical(|ui| {
            // Header section
            ui.horizontal(|ui| {
                ui.heading(format!("{} Downloads", Icons::DOWNLOAD));
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Add Download button
                    if ui.button(format!("{} Add Download", Icons::DOWNLOAD)).clicked() {
                        self.show_add_dialog = true;
                        self.dialog_url.clear();
                        self.detected_scripts.clear();
                        self.selected_script = None;
                    }
                    
                    // Tests button (only show in dev mode)
                    if settings.dev_mode {
                        if ui.button("🧪 Tests").clicked() {
                            self.test_dialog.open_dialog();
                        }
                    }
                });
            });
            
            ui.separator();
            ui.add_space(8.0);

            // Active downloads section - takes remaining height
            if !self.downloads.is_empty() {
                ui.heading(format!("{} Active Downloads", Icons::LOADING));
                ui.add_space(4.0);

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
                        ui.add_space(40.0);
                        ui.colored_label(tokens.text_secondary, format!("{} No active downloads", Icons::INFO));
                        ui.add_space(8.0);
                        ui.colored_label(tokens.text_tertiary, "Click 'Add Download' to start a new download");
                    },
                );
            }
        });

        // Handle test dialog
        if let Some(test_type) = self.test_dialog.show(ctx, &tokens) {
            self.handle_test_selection(test_type);
        }

        // Handle add download modal dialog
        self.show_add_download_dialog(ui, ctx, settings, navigate_to_settings);
    }

    fn show_add_download_dialog(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, settings: &crate::data::Settings, navigate_to_settings: &mut bool) {
        if !self.show_add_dialog {
            return;
        }

        // Handle escape key to close dialog
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_add_dialog = false;
            return;
        }
        
        let tokens = ctx.icnx_tokens();
        
        // Modal background
        let screen_rect = ctx.screen_rect();
        let modal_size = egui::Vec2::new(500.0, 400.0);
        let modal_pos = egui::Pos2::new(
            (screen_rect.width() - modal_size.x) / 2.0,
            (screen_rect.height() - modal_size.y) / 2.0,
        );

        // Semi-transparent background that closes dialog when clicked
        egui::Area::new("modal_background".into())
            .fixed_pos(egui::Pos2::ZERO)
            .order(egui::Order::Background)
            .show(ctx, |ui| {
                let response = ui.allocate_response(screen_rect.size(), egui::Sense::click());
                ui.painter().rect_filled(
                    screen_rect,
                    egui::Rounding::ZERO,
                    egui::Color32::from_black_alpha(128),
                );
                
                // Close dialog when background is clicked
                if response.clicked() {
                    self.show_add_dialog = false;
                }
            });

        // Dialog window - render on top with higher order
        let mut dialog_open = true;
        egui::Area::new("add_download_dialog".into())
            .fixed_pos(modal_pos)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::window(ui.style())
                    .fill(tokens.panel_bg)
                    .stroke(egui::Stroke::new(1.0, tokens.border_primary))
                    .rounding(tokens.panel_corner_radius)
                    .inner_margin(16.0)
                    .show(ui, |ui| {
                        ui.set_min_size(modal_size);
                        ui.set_max_size(modal_size);
                        
                        ui.vertical(|ui| {
                            // Header with close button
                            ui.horizontal(|ui| {
                                ui.heading(format!("{} Add Download", Icons::DOWNLOAD));
                                
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("✕").clicked() {
                                        dialog_open = false;
                                    }
                                });
                            });
                            
                            ui.separator();
                            ui.add_space(8.0);

                            // URL input section
                            ui.horizontal(|ui| {
                                ui.label(format!("{} URL:", Icons::LINK));
                                let url_response = ui.text_edit_singleline(&mut self.dialog_url);

                                if url_response.changed() {
                                    // Validate URL as user types
                                    if !self.dialog_url.is_empty() && !is_valid_url(&self.dialog_url) {
                                        ui.colored_label(
                                            tokens.error_color,
                                            format!("{} Invalid URL", Icons::ERROR),
                                        );
                                    } else if !self.dialog_url.is_empty() {
                                        // Detect matching scripts for the URL
                                        self.detected_scripts =
                                            self.script_detector.detect_scripts_for_url(&self.dialog_url);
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
                                                    .open_for_url(self.dialog_url.clone(), self.detected_scripts.clone());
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
                                                    .open_for_url(self.dialog_url.clone(), self.detected_scripts.clone());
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
                                let truncated_dir = if dir_display.len() > 40 {
                                    format!("...{}", &dir_display[dir_display.len() - 37..])
                                } else {
                                    dir_display.to_string()
                                };
                                
                                ui.colored_label(tokens.text_primary, &truncated_dir);
                                
                                if ui.link("(Change)").clicked() {
                                    *navigate_to_settings = true;
                                    self.show_add_dialog = false;
                                }
                            });

                            ui.add_space(16.0);

                            // Action buttons
                            ui.horizontal(|ui| {
                                let can_download = !self.dialog_url.is_empty()
                                    && is_valid_url(&self.dialog_url)
                                    && !self.dialog_is_downloading;

                                if ui
                                    .add_enabled(
                                        can_download,
                                        egui::Button::new(format!("{} Download", Icons::DOWNLOAD))
                                            .min_size(egui::Vec2::new(100.0, 32.0)),
                                    )
                                    .clicked()
                                {
                                    self.start_dialog_download(settings);
                                }

                                if ui.button("Cancel").clicked() {
                                    dialog_open = false;
                                }

                                if self.dialog_is_downloading {
                                    ui.spinner();
                                    ui.label("Starting...");
                                }
                            });

                            ui.add_space(12.0);

                            // Instructions
                            ui.colored_label(
                                tokens.text_secondary,
                                "💡 Your download will appear in the download list below."
                            );
                        });
                    });
            });

        // Handle script picker dialog
        if let Some(selected_script) = self.script_picker_dialog.show(ctx, &tokens) {
            self.selected_script = Some(selected_script);
        }
        
        // Update dialog state if window was closed via X button
        if !dialog_open {
            self.show_add_dialog = false;
        }
    }

    fn start_dialog_download(&mut self, settings: &crate::data::Settings) {
        if self.dialog_url.is_empty() {
            return;
        }

        self.dialog_is_downloading = true;

        // Send toast notification
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: "Download started".to_string(),
            level: ToastLevel::Info,
        });

        // Start the download using std::thread to avoid runtime context issues
        let url = self.dialog_url.clone();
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

        // Clear dialog state and close
        self.dialog_url.clear();
        self.selected_script = None;
        self.detected_scripts.clear();
        self.dialog_is_downloading = false;
        self.show_add_dialog = false;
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

    fn start_test_download(&mut self) {
        // Use a small test file for demonstration
        let test_url = "https://httpbin.org/bytes/1024000"; // 1MB test file
        let destination = std::path::PathBuf::from(&format!("{}/downloads", std::env::var("HOME").unwrap_or_else(|_| ".".to_string())));
        
        // Ensure the download directory exists
        if let Err(e) = std::fs::create_dir_all(&destination) {
            let _ = self.event_sender.send(AppEvent::ShowToast {
                message: format!("Failed to create download directory: {}", e),
                level: ToastLevel::Error,
            });
            return;
        }
        
        // Create initial progress entry
        let progress = DownloadProgress {
            progress: 0.0,
            downloaded: 0,
            total: Some(1024000), // 1MB
            speed: 0.0,
            eta: None,
            status: "Starting".to_string(),
            url: test_url.to_string(),
            filename: "test-download.bin".to_string(),
            error: None,
            paused: false,
            total_items: None,
            failed_items: None,
            skipped_items: None,
        };

        self.downloads.insert(test_url.to_string(), progress);

        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: "Starting real test download (1MB file)...".to_string(),
            level: ToastLevel::Info,
        });

        // Start the real download
        let url = test_url.to_string();
        let sender = self.event_sender.clone();
        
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
    }

    fn start_test_video_download(&mut self) {
        // Use a real video file from Sample Videos (Creative Commons)
        let test_url = "https://sample-videos.com/zip/10/mp4/SampleVideo_1280x720_1mb.mp4";
        let destination = std::path::PathBuf::from(&format!("{}/downloads", std::env::var("HOME").unwrap_or_else(|_| ".".to_string())));
        
        // Ensure the download directory exists
        if let Err(e) = std::fs::create_dir_all(&destination) {
            let _ = self.event_sender.send(AppEvent::ShowToast {
                message: format!("Failed to create download directory: {}", e),
                level: ToastLevel::Error,
            });
            return;
        }
        
        // Create initial progress entry
        let progress = DownloadProgress {
            progress: 0.0,
            downloaded: 0,
            total: Some(1048576), // ~1MB
            speed: 0.0,
            eta: None,
            status: "Starting".to_string(),
            url: test_url.to_string(),
            filename: "sample_video_720p_1mb.mp4".to_string(),
            error: None,
            paused: false,
            total_items: None,
            failed_items: None,
            skipped_items: None,
        };

        self.downloads.insert(test_url.to_string(), progress);

        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: "Starting video download (1280x720 MP4, ~1MB)...".to_string(),
            level: ToastLevel::Info,
        });

        // Start the real download
        let url = test_url.to_string();
        let sender = self.event_sender.clone();
        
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
    }

    fn start_test_picture_download(&mut self) {
        // Use a real high-quality image from Lorem Picsum
        let test_url = "https://picsum.photos/1920/1080.jpg";
        let destination = std::path::PathBuf::from(&format!("{}/downloads", std::env::var("HOME").unwrap_or_else(|_| ".".to_string())));
        
        // Ensure the download directory exists
        if let Err(e) = std::fs::create_dir_all(&destination) {
            let _ = self.event_sender.send(AppEvent::ShowToast {
                message: format!("Failed to create download directory: {}", e),
                level: ToastLevel::Error,
            });
            return;
        }
        
        // Create initial progress entry
        let progress = DownloadProgress {
            progress: 0.0,
            downloaded: 0,
            total: Some(524288), // ~512KB estimated for JPEG
            speed: 0.0,
            eta: None,
            status: "Starting".to_string(),
            url: test_url.to_string(),
            filename: "sample_picture_1920x1080.jpg".to_string(),
            error: None,
            paused: false,
            total_items: None,
            failed_items: None,
            skipped_items: None,
        };

        self.downloads.insert(test_url.to_string(), progress);

        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: "Starting picture download (1920x1080 JPEG, ~512KB)...".to_string(),
            level: ToastLevel::Info,
        });

        // Start the real download
        let url = test_url.to_string();
        let sender = self.event_sender.clone();
        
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

    fn cancel_download(&mut self, url: String) {
        // Signal thread to cancel if it's a stress test
        if let Some((_, cancelled_flag)) = self.active_threads.get(&url) {
            cancelled_flag.store(true, Ordering::Relaxed);
        }
        
        // Remove from active threads and downloads
        self.active_threads.remove(&url);
        self.downloads.remove(&url);
        
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: "Download cancelled".to_string(),
            level: ToastLevel::Warning,
        });
    }

    fn pause_download(&mut self, url: String) {
        // Signal thread to pause if it's a stress test
        if let Some((paused_flag, _)) = self.active_threads.get(&url) {
            paused_flag.store(true, Ordering::Relaxed);
        }
        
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
        // Signal thread to resume if it's a stress test
        if let Some((paused_flag, _)) = self.active_threads.get(&url) {
            paused_flag.store(false, Ordering::Relaxed);
        }
        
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

    pub fn handle_download_complete(&mut self, url: String, path: std::path::PathBuf) {
        // Clean up thread tracking
        self.active_threads.remove(&url);
        self.downloads.remove(&url);
        
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: format!("Download completed! Saved to: {}", path.display()),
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
    
    fn handle_test_selection(&mut self, test_type: TestType) {
        match test_type {
            TestType::DemoProgress => self.demo_scrape_progress(),
            TestType::RealDownload => self.start_test_download(),
            TestType::VideoDownload => self.start_test_video_download(),
            TestType::PictureDownload => self.start_test_picture_download(),
            TestType::StressTestHeavy => self.start_stress_test_heavy(),
            TestType::StressTestMedium => self.start_stress_test_medium(),
            TestType::StressTestMixed => self.start_stress_test_mixed(),
        }
    }

    fn start_stress_test_heavy(&mut self) {
        self.start_stress_test_with_params(
            "https://archive.org/download/BigBuckBunny_328/BigBuckBunny_512kb.mp4",
            "4K_Video_Collection.zip", 
            16_000_000_000u64, // 16GB total (4 files x 4GB each)
            4,
            "4K Video Collection"
        );
    }

    fn start_stress_test_medium(&mut self) {
        self.start_stress_test_with_params(
            "https://sample-videos.com/zip/10/mp4/SampleVideo_1280x720_1mb.zip",
            "HD_Sample_Pack.zip",
            500_000_000u64, // 500MB total (5 files x 100MB each) 
            5,
            "HD Video Sample Pack"
        );
    }

    fn start_stress_test_mixed(&mut self) {
        self.start_stress_test_with_params(
            "https://github.com/microsoft/vscode/archive/refs/heads/main.zip",
            "Software_Bundle.zip",
            2_837_000_000u64, // ~2.8GB mixed content
            847, // Many files of different sizes
            "Open Source Software Bundle"
        );
    }

    fn start_stress_test_with_params(&mut self, url: &str, filename: &str, total_size: u64, file_count: u32, description: &str) {
        // Create thread control flags
        let paused_flag = Arc::new(AtomicBool::new(false));
        let cancelled_flag = Arc::new(AtomicBool::new(false));
        
        // Store thread control in active_threads
        self.active_threads.insert(
            url.to_string(),
            (paused_flag.clone(), cancelled_flag.clone())
        );
        
        // Create initial progress for the stress test download
        let initial_progress = DownloadProgress {
            progress: 0.0,
            downloaded: 0,
            total: Some(total_size),
            speed: 0.0,
            eta: Some((total_size / 1_000_000) as u64), // Rough initial ETA
            status: "Connecting...".to_string(),
            url: url.to_string(),
            filename: filename.to_string(),
            error: None,
            paused: false,
            total_items: Some(file_count),
            failed_items: Some(0),
            skipped_items: Some(0),
        };
        
        self.downloads.insert(url.to_string(), initial_progress);
        
        // Start the stress test simulation in a separate thread
        let url_clone = url.to_string();
        let sender = self.event_sender.clone();
        let total_size_clone = total_size;
        let filename_clone = filename.to_string();
        
        std::thread::spawn(move || {
            // Simulate realistic download phases
            let phases = vec![
                ("Connecting...", 0.0, 0.0, 100), // 100ms steps for responsiveness
                ("Starting download...", 0.01, 50_000.0, 100),
                ("Downloading", 0.15, 2_500_000.0, 100),
                ("Downloading", 0.35, 4_200_000.0, 100),
                ("Downloading", 0.50, 3_800_000.0, 100),
                ("Downloading", 0.68, 3_200_000.0, 100),
                ("Downloading", 0.82, 2_100_000.0, 100),
                ("Downloading", 0.93, 1_500_000.0, 100),
                ("Finalizing...", 0.98, 800_000.0, 100),
                ("Complete", 1.0, 0.0, 100),
            ];
            
            let mut current_phase = 0;
            let mut phase_progress = 0.0;
            let total_steps_per_phase = 50; // 50 steps × 100ms = 5s per phase
            
            while current_phase < phases.len() {
                // Check for cancellation
                if cancelled_flag.load(Ordering::Relaxed) {
                    return; // Exit thread completely
                }
                
                // Handle pause state
                while paused_flag.load(Ordering::Relaxed) {
                    // Send paused status update
                    if let Some(progress) = phases.get(current_phase) {
                        let (_status, target_progress, _speed, _) = progress;
                        let current_progress = if current_phase == 0 {
                            *target_progress
                        } else {
                            let prev_progress = if current_phase > 0 { phases[current_phase - 1].1 } else { 0.0 };
                            prev_progress + (target_progress - prev_progress) * phase_progress
                        };
                        
                        let downloaded = (total_size_clone as f64 * current_progress as f64) as u64;
                        let processed_items = (file_count as f32 * current_progress) as u32;
                        
                        let updated_progress = DownloadProgress {
                            progress: current_progress,
                            downloaded,
                            total: Some(total_size_clone),
                            speed: 0.0, // No speed when paused
                            eta: None,
                            status: "Paused".to_string(),
                            url: url_clone.clone(),
                            filename: filename_clone.clone(),
                            error: None,
                            paused: true,
                            total_items: Some(file_count),
                            failed_items: Some(std::cmp::min(2, processed_items / 50)),
                            skipped_items: Some(std::cmp::min(5, processed_items / 30)),
                        };
                        
                        let _ = sender.send(AppEvent::DownloadProgress {
                            url: url_clone.clone(),
                            progress: updated_progress,
                        });
                    }
                    
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    
                    // Check for cancellation while paused
                    if cancelled_flag.load(Ordering::Relaxed) {
                        return;
                    }
                }
                
                // Process current phase
                if let Some((status, target_progress, speed, _)) = phases.get(current_phase) {
                    let prev_progress = if current_phase > 0 { phases[current_phase - 1].1 } else { 0.0 };
                    let current_progress = prev_progress + (target_progress - prev_progress) * phase_progress;
                    
                    let downloaded = (total_size_clone as f64 * current_progress as f64) as u64;
                    let eta = if *speed > 0.0 {
                        Some(((total_size_clone - downloaded) as f64 / speed) as u64)
                    } else {
                        None
                    };
                    
                    let processed_items = (file_count as f32 * current_progress) as u32;
                    let failed_items = if current_progress > 0.5 { 
                        Some(std::cmp::min(2, processed_items / 50))
                    } else { 
                        Some(0) 
                    };
                    
                    let skipped_items = if current_progress > 0.3 {
                        Some(std::cmp::min(5, processed_items / 30))
                    } else {
                        Some(0)
                    };
                    
                    let updated_progress = DownloadProgress {
                        progress: current_progress,
                        downloaded,
                        total: Some(total_size_clone),
                        speed: *speed,
                        eta,
                        status: status.to_string(),
                        url: url_clone.clone(),
                        filename: filename_clone.clone(),
                        error: None,
                        paused: false,
                        total_items: Some(file_count),
                        failed_items,
                        skipped_items,
                    };
                    
                    let _ = sender.send(AppEvent::DownloadProgress {
                        url: url_clone.clone(),
                        progress: updated_progress,
                    });
                    
                    // Advance phase progress
                    phase_progress += 1.0 / total_steps_per_phase as f32;
                    if phase_progress >= 1.0 {
                        phase_progress = 0.0;
                        current_phase += 1;
                    }
                }
                
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            
            // Send completion event if not cancelled
            if !cancelled_flag.load(Ordering::Relaxed) {
                let _ = sender.send(AppEvent::DownloadComplete {
                    url: url_clone,
                    path: std::path::PathBuf::from("/mock/downloads").join(filename_clone),
                });
            }
        });
        
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: format!("Stress Test Started: {}", description),
            level: ToastLevel::Info,
        });
    }
}
