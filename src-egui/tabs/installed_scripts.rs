use eframe::egui;
use tokio::sync::mpsc;

use crate::events::AppEvent;
use crate::core::model::ScriptInfo;

pub struct InstalledScriptsTab {
    scripts: Vec<ScriptInfo>,
    event_sender: mpsc::UnboundedSender<AppEvent>,
    loading: bool,
}

impl InstalledScriptsTab {
    pub fn new(event_sender: mpsc::UnboundedSender<AppEvent>) -> Self {
        let mut tab = Self {
            scripts: Vec::new(),
            event_sender,
            loading: false,
        };
        
        // Load scripts on startup
        tab.load_scripts();
        
        tab
    }
    
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        ui.heading("Installed Scripts");
        ui.separator();
        
        if self.loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Loading scripts...");
            });
            return;
        }
        
        if self.scripts.is_empty() {
            ui.vertical_centered(|ui| {
                ui.label("No scripts installed");
                if ui.button("Refresh").clicked() {
                    self.load_scripts();
                }
            });
            return;
        }
        
        // Scripts grid
        ui.horizontal(|ui| {
            if ui.button("Refresh").clicked() {
                self.load_scripts();
            }
        });
        
        ui.separator();
        
        egui::ScrollArea::vertical().show(ui, |ui| {
            let scripts_clone = self.scripts.clone();
            for script in &scripts_clone {
                self.render_script_card(ui, script);
            }
        });
    }
    
    fn render_script_card(&mut self, ui: &mut egui::Ui, script: &ScriptInfo) {
        egui::Frame::none()
            .fill(ui.visuals().faint_bg_color)
            .inner_margin(egui::Margin::same(8.0))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.strong(&script.name);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Run").clicked() {
                                self.run_script(script);
                            }
                        });
                    });
                    
                    ui.label(&script.description);
                    
                    ui.horizontal(|ui| {
                        ui.small(format!("v{}", script.version));
                        ui.small(format!("by {}", script.author));
                        
                        if let Some(category) = &script.category {
                            ui.small(format!("Category: {}", category));
                        }
                    });
                });
            });
        
        ui.add_space(4.0);
    }
    
    fn load_scripts(&mut self) {
        self.loading = true;
        self.scripts.clear();
        
        // Mock scripts for now
        self.scripts = vec![
            ScriptInfo {
                name: "Multi Test".to_string(),
                description: "Downloads multiple test images".to_string(),
                version: "1.0".to_string(),
                author: "ICNX".to_string(),
                category: Some("Test".to_string()),
                tags: Some(vec!["test".to_string(), "images".to_string()]),
                icon: None,
                website: None,
                supported_domains: None,
                options: None,
                dir: "scripts/multi-test".to_string(),
            },
            ScriptInfo {
                name: "Web Scraping Dev Consumables".to_string(),
                description: "Scrapes consumable items from web-scraping.dev".to_string(),
                version: "1.0".to_string(),
                author: "ICNX".to_string(),
                category: Some("Scraper".to_string()),
                tags: Some(vec!["scraping".to_string(), "images".to_string()]),
                icon: None,
                website: None,
                supported_domains: Some(vec!["web-scraping.dev".to_string()]),
                options: None,
                dir: "scripts/web-scraping-dev-consumables".to_string(),
            },
        ];
        
        self.loading = false;
    }
    
    fn run_script(&mut self, script: &ScriptInfo) {
        // TODO: Implement script execution
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: format!("Running script: {}", script.name),
            level: crate::events::ToastLevel::Info,
        });
    }
}
