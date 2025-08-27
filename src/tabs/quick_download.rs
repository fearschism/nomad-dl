use eframe::egui;
use std::collections::HashMap;
use tokio::sync::mpsc;

use crate::events::{AppEvent, DownloadProgress, ToastLevel};
use crate::utils::{format_bytes, is_valid_url};
use crate::theme::{ContextExt, Icons};

pub struct QuickDownloadTab {
    url: String,
    destination: String,
    is_downloading: bool,
    downloads: HashMap<String, DownloadProgress>,
    event_sender: mpsc::UnboundedSender<AppEvent>,
}

impl QuickDownloadTab {
    pub fn new(event_sender: mpsc::UnboundedSender<AppEvent>) -> Self {
        Self {
            url: String::new(),
            destination: String::new(),
            is_downloading: false,
            downloads: HashMap::new(),
            event_sender,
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
                        ui.colored_label(tokens.error_color, format!("{} Invalid URL", Icons::ERROR));
                    }
                }
            });
            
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
                
                if ui.add_enabled(can_download, egui::Button::new(format!("{} Download", Icons::DOWNLOAD))).clicked() {
                    self.start_download();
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
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let downloads_clone: Vec<_> = self.downloads.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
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
                    }
                );
            }
        });
    }
    
    fn render_download_card(&mut self, ui: &mut egui::Ui, url: &str, progress: &DownloadProgress) {
        let tokens = ui.ctx().icnx_tokens();
        
        tokens.card_frame().show(ui, |ui| {
            ui.vertical(|ui| {
                // Filename and URL
                ui.horizontal(|ui| {
                    ui.strong(&progress.filename);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button(Icons::CLOSE).clicked() {
                            // Cancel download
                            self.cancel_download(url.to_string());
                        }
                    });
                });
                
                ui.colored_label(tokens.text_secondary, url);
                
                // Progress bar
                let progress_bar = egui::ProgressBar::new(progress.progress)
                    .text(format!("{:.1}%", progress.progress * 100.0));
                ui.add(progress_bar);
                
                // Status info
                ui.horizontal(|ui| {
                    ui.colored_label(tokens.text_tertiary, format!("Speed: {}/s", format_bytes(progress.speed as u64)));
                    
                    if let Some(eta) = progress.eta {
                            ui.small(format!("ETA: {}s", eta));
                        }
                        
                        if let Some(total) = progress.total {
                            ui.small(format!("{} / {}", 
                                format_bytes(progress.downloaded), 
                                format_bytes(total)
                            ));
                        } else {
                            ui.small(format!("{} downloaded", format_bytes(progress.downloaded)));
                        }
                    });
                });
            });
        
        ui.add_space(4.0);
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
}
