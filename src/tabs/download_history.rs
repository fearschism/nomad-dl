use eframe::egui;
use crate::data::{load_history, DownloadRecord};
use crate::utils::{format_bytes, truncate_string};
use crate::theme::Icons;

pub struct DownloadHistoryTab {
    history_items: Vec<DownloadRecord>,
    filter_text: String,
    loading: bool,
}

impl DownloadHistoryTab {
    pub fn new() -> Self {
        let mut tab = Self {
            history_items: Vec::new(),
            filter_text: String::new(),
            loading: false,
        };
        
        tab.load_history();
        tab
    }
    
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        ui.vertical(|ui| {
            // Header and toolbar - fixed height
            ui.heading(format!("{} Download History", Icons::HISTORY));
            ui.separator();
            
            // Toolbar
            ui.horizontal(|ui| {
                ui.label(format!("{} Filter:", Icons::SEARCH));
                ui.text_edit_singleline(&mut self.filter_text);
                
                if ui.button(format!("{} Refresh", Icons::REFRESH)).clicked() {
                    self.load_history();
                }
                
                if ui.button(format!("{} Clear History", Icons::DELETE)).clicked() {
                    self.clear_history();
                }
            });
            
            ui.separator();
            
            if self.loading {
                // Center loading state in remaining space
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(ui.available_width(), ui.available_height()),
                    egui::Layout::centered_and_justified(egui::Direction::TopDown),
                    |ui| {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Loading history...");
                        });
                    }
                );
                return;
            }
            
            if self.history_items.is_empty() {
                // Center empty state in remaining space
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(ui.available_width(), ui.available_height()),
                    egui::Layout::centered_and_justified(egui::Direction::TopDown),
                    |ui| {
                        ui.label(format!("{} No download history", Icons::INFO));
                    }
                );
                return;
            }
            
            // Filter items
            let filtered_items: Vec<_> = self.history_items
                .iter()
                .filter(|item| {
                    if self.filter_text.is_empty() {
                        true
                    } else {
                        item.filename.to_lowercase().contains(&self.filter_text.to_lowercase())
                            || item.url.to_lowercase().contains(&self.filter_text.to_lowercase())
                    }
                })
                .cloned()
                .collect();
            
            let filtered_count = filtered_items.len();
            
            // History table - takes remaining height
            egui::ScrollArea::vertical()
                .id_source("download_history_table")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Grid::new("history_grid")
                        .num_columns(5)
                        .striped(true)
                        .show(ui, |ui| {
                            // Header
                            ui.strong("Filename");
                            ui.strong("URL");
                            ui.strong("Size");
                            ui.strong("Status");
                            ui.strong("Date");
                            ui.end_row();
                            
                            // Rows
                            for item in &filtered_items {
                                ui.label(truncate_string(&item.filename, 30));
                                ui.label(truncate_string(&item.url, 50));
                                
                                let size_text = if let Some(size) = item.size {
                                    format_bytes(size)
                                } else {
                                    "Unknown".to_string()
                                };
                                ui.label(size_text);
                                
                                // Status with color
                                let status_color = match item.status.as_str() {
                                    "Completed" => egui::Color32::GREEN,
                                    "Failed" => egui::Color32::RED,
                                    "Deleted" => egui::Color32::GRAY,
                                    _ => ui.visuals().text_color(),
                                };
                                ui.colored_label(status_color, &item.status);
                                
                                // Format timestamp
                                let date = chrono::DateTime::from_timestamp(item.created_at, 0)
                                    .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
                                    .unwrap_or_else(|| "Unknown".to_string());
                                ui.label(date);
                                
                                ui.end_row();
                            }
                        });
                });
            
            ui.separator();
            ui.label(format!("Total items: {} (filtered: {})", 
                self.history_items.len(), 
                filtered_count
            ));
        });
    }
    
    fn load_history(&mut self) {
        self.loading = true;
        
        let history = load_history(); // load_history() returns History directly
        if history.items.is_empty() {
            // Mock some history data for demo
            self.history_items = vec![
                DownloadRecord {
                    id: "1".to_string(),
                    session_id: "session1".to_string(),
                    url: "https://example.com/file1.jpg".to_string(),
                    filename: "file1.jpg".to_string(),
                    dir: std::path::PathBuf::from("/downloads"),
                    size: Some(1024 * 1024), // 1MB
                    status: "Completed".to_string(),
                    file_type: Some("image".to_string()),
                    script_name: None,
                    source_url: None,
                    created_at: chrono::Utc::now().timestamp() - 3600, // 1 hour ago
                },
                DownloadRecord {
                    id: "2".to_string(),
                    session_id: "session2".to_string(),
                    url: "https://example.com/document.pdf".to_string(),
                    filename: "document.pdf".to_string(),
                    dir: std::path::PathBuf::from("/downloads"),
                    size: Some(2 * 1024 * 1024), // 2MB
                    status: "Failed".to_string(),
                    file_type: Some("document".to_string()),
                    script_name: Some("Test Script".to_string()),
                    source_url: None,
                    created_at: chrono::Utc::now().timestamp() - 1800, // 30 minutes ago
                },
            ];
        } else {
            self.history_items = history.items;
        }
        
        self.loading = false;
    }
    
    fn clear_history(&mut self) {
        self.history_items.clear();
        // TODO: Also clear the persistent history file
    }
}
