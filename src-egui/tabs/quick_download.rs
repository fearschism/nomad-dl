use eframe::egui;
use std::collections::HashMap;
use tokio::sync::mpsc;

use crate::events::{AppEvent, DownloadProgress, ToastLevel};
use crate::utils::{format_bytes, is_valid_url};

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
    
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        ui.heading("Quick Download");
        ui.separator();
        
        // URL input section
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("URL:");
                let url_response = ui.text_edit_singleline(&mut self.url);
                
                if url_response.changed() {
                    // Validate URL as user types
                    if !self.url.is_empty() && !is_valid_url(&self.url) {
                        ui.colored_label(egui::Color32::RED, "Invalid URL");
                    }
                }
            });
            
            ui.horizontal(|ui| {
                ui.label("Destination:");
                ui.text_edit_singleline(&mut self.destination);
                
                if ui.button("Browse").clicked() {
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
                
                if ui.add_enabled(can_download, egui::Button::new("Download")).clicked() {
                    self.start_download();
                }
                
                if self.is_downloading {
                    ui.spinner();
                    ui.label("Downloading...");
                }
            });
        });
        
        ui.separator();
        
        // Active downloads section
        if !self.downloads.is_empty() {
            ui.heading("Active Downloads");
            
            let downloads_clone: Vec<_> = self.downloads.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            for (url, progress) in downloads_clone {
                self.render_download_card(ui, &url, &progress);
            }
        }
    }
    
    fn render_download_card(&mut self, ui: &mut egui::Ui, url: &str, progress: &DownloadProgress) {
        egui::Frame::none()
            .fill(ui.visuals().faint_bg_color)
            .inner_margin(egui::Margin::same(8.0))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    // Filename and URL
                    ui.horizontal(|ui| {
                        ui.strong(&progress.filename);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("❌").clicked() {
                                // Cancel download
                                self.cancel_download(url.to_string());
                            }
                        });
                    });
                    
                    ui.small(url);
                    
                    // Progress bar
                    let progress_bar = egui::ProgressBar::new(progress.progress)
                        .text(format!("{:.1}%", progress.progress * 100.0));
                    ui.add(progress_bar);
                    
                    // Status info
                    ui.horizontal(|ui| {
                        ui.small(format!("Speed: {}/s", format_bytes(progress.speed as u64)));
                        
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
        
        // For now, simulate download completion after 2 seconds
        let url = self.url.clone();
        let sender = self.event_sender.clone();
        tokio::spawn(async move {
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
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
