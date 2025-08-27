use eframe::egui;
use tokio::sync::mpsc;

use crate::events::{AppEvent, ToastLevel};
use crate::core::model::{DownloadItem, EmitPayload};

pub struct PlaygroundTab {
    code: String,
    output: String,
    is_running: bool,
    event_sender: mpsc::UnboundedSender<AppEvent>,
    scrape_items: Vec<DownloadItem>,
}

impl PlaygroundTab {
    pub fn new(event_sender: mpsc::UnboundedSender<AppEvent>) -> Self {
        Self {
            code: DEFAULT_CODE.to_string(),
            output: String::new(),
            is_running: false,
            event_sender,
            scrape_items: Vec::new(),
        }
    }
    
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        ui.heading("JavaScript Playground");
        ui.separator();
        
        // Toolbar
        ui.horizontal(|ui| {
            let can_run = !self.is_running && !self.code.trim().is_empty();
            
            if ui.add_enabled(can_run, egui::Button::new("▶ Run")).clicked() {
                self.run_code();
            }
            
            if ui.button("Clear").clicked() {
                self.code.clear();
                self.output.clear();
                self.scrape_items.clear();
            }
            
            if ui.button("Reset").clicked() {
                self.code = DEFAULT_CODE.to_string();
                self.output.clear();
                self.scrape_items.clear();
            }
            
            if self.is_running {
                ui.spinner();
                ui.label("Running...");
            }
        });
        
        ui.separator();
        
        // Split view: code editor on left, output on right
        ui.horizontal(|ui| {
            // Code editor panel
            ui.vertical(|ui| {
                ui.label("JavaScript Code:");
                
                egui::ScrollArea::vertical()
                    .max_height(400.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.code)
                                .font(egui::TextStyle::Monospace)
                                .code_editor()
                                .desired_rows(20)
                                .desired_width(f32::INFINITY)
                        );
                    });
            });
            
            ui.separator();
            
            // Output panel
            ui.vertical(|ui| {
                ui.label("Output:");
                
                egui::ScrollArea::vertical()
                    .max_height(200.0)
                    .show(ui, |ui| {
                        if !self.output.is_empty() {
                            ui.add(
                                egui::TextEdit::multiline(&mut self.output)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_rows(10)
                                    .desired_width(f32::INFINITY)
                            );
                        }
                    });
                
                if !self.scrape_items.is_empty() {
                    ui.separator();
                    ui.label("Scraped Items:");
                    
                    egui::ScrollArea::vertical()
                        .max_height(200.0)
                        .show(ui, |ui| {
                            for (i, item) in self.scrape_items.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.label(format!("{}.", i + 1));
                                    ui.label(&item.url);
                                    if let Some(filename) = &item.filename {
                                        ui.label(format!("({})", filename));
                                    }
                                });
                            }
                        });
                }
            });
        });
    }
    
    fn run_code(&mut self) {
        self.is_running = true;
        self.output.clear();
        self.scrape_items.clear();
        
        // TODO: Implement actual JavaScript execution using boa_engine
        // For now, just simulate execution
        let _code = self.code.clone();
        let sender = self.event_sender.clone();
        
        tokio::spawn(async move {
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            
            let _ = sender.send(AppEvent::ShowToast {
                message: "Code execution completed (mock)".to_string(),
                level: ToastLevel::Success,
            });
        });
        
        self.output = "Mock execution completed.\nIn the real implementation, this would show JavaScript output and any errors.".to_string();
        self.is_running = false;
    }
    
    pub fn handle_scrape_item(&mut self, item: DownloadItem) {
        self.scrape_items.push(item);
    }
    
    pub fn handle_scrape_done(&mut self, payload: EmitPayload) {
        self.output = format!("Scrape completed!\nDirectory: {:?}\nItems: {}", 
            payload.dir, payload.items.len());
        self.scrape_items.extend(payload.items);
    }
}

const DEFAULT_CODE: &str = r#"// Playground (JavaScript)
// Write any JS here. We provide a global emit(payload) function.
// Return value is ignored; use emit({ dir, items: [...] }) like in scripts.

function main() {
  const items = [
    {
      url: 'https://httpbin.org/json',
      filename: 'example.json',
      title: 'Example JSON',
      type: 'document',
      headers: { 'User-Agent': 'ICNX-Playground/1.0' },
    },
  ];
  emit({ dir: 'playground', items });
}

main();"#;
