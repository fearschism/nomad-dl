use eframe::egui;
use tokio::sync::mpsc;

use crate::core::script_detector::{ScriptDetector, ScriptInfo};
use crate::events::AppEvent;
use crate::theme::Icons;

pub struct InstalledScriptsTab {
    script_detector: ScriptDetector,
    event_sender: mpsc::UnboundedSender<AppEvent>,
    loading: bool,
}

impl InstalledScriptsTab {
    pub fn new(event_sender: mpsc::UnboundedSender<AppEvent>) -> Self {
        let script_detector = ScriptDetector::new().unwrap_or_else(|e| {
            eprintln!("Failed to initialize script detector: {}", e);
            // Create a fallback detector with no scripts
            ScriptDetector {
                scripts: Vec::new(),
            }
        });

        Self {
            script_detector,
            event_sender,
            loading: false,
        }
    }

    fn refresh_scripts(&mut self) {
        if let Err(e) = self.script_detector.refresh() {
            eprintln!("Failed to refresh scripts: {}", e);
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        ui.vertical(|ui| {
            // Header section - fixed height
            ui.heading(format!("{} Installed Scripts", Icons::SCRIPTS));
            ui.separator();

            if self.loading {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(format!("{} Loading scripts...", Icons::LOADING));
                });
                return;
            }

            if self.script_detector.scripts.is_empty() {
                // Use the full available height for the centered content
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(ui.available_width(), ui.available_height()),
                    egui::Layout::centered_and_justified(egui::Direction::TopDown),
                    |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label("No scripts installed");
                            if ui.button(format!("{} Refresh", Icons::REFRESH)).clicked() {
                                self.refresh_scripts();
                            }
                        });
                    },
                );
                return;
            }

            // Toolbar
            ui.horizontal(|ui| {
                if ui.button("Refresh").clicked() {
                    self.refresh_scripts();
                }
            });

            ui.separator();

            // Scripts list - takes remaining height
            egui::ScrollArea::vertical()
                .id_source("installed_scripts_list")
                .auto_shrink([false, false]) // Don't shrink, take full available space
                .show(ui, |ui| {
                    let scripts_clone = self.script_detector.scripts.clone();
                    for script in &scripts_clone {
                        self.render_script_card(ui, script);
                    }
                });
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

    fn run_script(&mut self, script: &ScriptInfo) {
        // TODO: Implement script execution
        let _ = self.event_sender.send(AppEvent::ShowToast {
            message: format!("Running script: {}", script.name),
            level: crate::events::ToastLevel::Info,
        });
    }
}
