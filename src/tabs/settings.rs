use eframe::egui;
use crate::data::{Settings, Theme};
use crate::theme::Icons;

pub struct SettingsTab {
    temp_download_dir: String,
}

impl SettingsTab {
    pub fn new() -> Self {
        Self {
            temp_download_dir: String::new(),
        }
    }
    
    pub fn show(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context, settings: &mut Settings, settings_changed: &mut bool) {
        ui.vertical(|ui| {
            // Header - fixed height
            ui.heading(format!("{} Settings", Icons::SETTINGS));
            ui.separator();
            
            // Settings content - takes remaining height
            egui::ScrollArea::vertical()
                .id_source("settings_panel")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Download settings
                    ui.collapsing("Download Settings", |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Default download directory:");
                        });
                        
                        ui.horizontal(|ui| {
                            // Initialize temp dir if empty
                            if self.temp_download_dir.is_empty() {
                                self.temp_download_dir = settings.default_download_dir.to_string_lossy().to_string();
                            }
                            
                            ui.text_edit_singleline(&mut self.temp_download_dir);
                            
                            if ui.button(format!("{} Browse", Icons::FOLDER)).clicked() {
                                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                    self.temp_download_dir = path.to_string_lossy().to_string();
                                    settings.default_download_dir = path;
                                    *settings_changed = true;
                                }
                            }
                        });
                        
                        ui.horizontal(|ui| {
                            ui.label("Max concurrent downloads:");
                            if ui.add(egui::DragValue::new(&mut settings.max_concurrent).range(1..=10)).changed() {
                                *settings_changed = true;
                            }
                        });
                        
                        ui.horizontal(|ui| {
                            ui.label("Retry attempts:");
                            if ui.add(egui::DragValue::new(&mut settings.retries).range(0..=10)).changed() {
                                *settings_changed = true;
                            }
                        });
                        
                        ui.horizontal(|ui| {
                            ui.label("Retry backoff (ms):");
                            if ui.add(egui::DragValue::new(&mut settings.backoff_ms).range(100..=10000)).changed() {
                                *settings_changed = true;
                            }
                        });
                        
                        ui.horizontal(|ui| {
                            ui.label("User Agent:");
                            if ui.text_edit_singleline(&mut settings.user_agent).changed() {
                                *settings_changed = true;
                            }
                        });
                    });
                    
                    ui.separator();
                    
                    // Appearance settings
                    ui.collapsing("Appearance", |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Theme:");
                            
                            let current_theme = match settings.theme {
                                Theme::Light => "Light",
                                Theme::Dark => "Dark",
                            };
                            
                            egui::ComboBox::from_id_source("theme_combo")
                                .selected_text(current_theme)
                                .show_ui(ui, |ui| {
                                    if ui.selectable_value(&mut settings.theme, Theme::Light, "Light").changed() {
                                        *settings_changed = true;
                                    }
                                    if ui.selectable_value(&mut settings.theme, Theme::Dark, "Dark").changed() {
                                        *settings_changed = true;
                                    }
                                });
                        });
                        
                        ui.horizontal(|ui| {
                            ui.label("Language:");
                            egui::ComboBox::from_id_source("language_combo")
                                .selected_text(&settings.language)
                                .show_ui(ui, |ui| {
                                    if ui.selectable_value(&mut settings.language, "en".to_string(), "English").changed() {
                                        *settings_changed = true;
                                    }
                                    if ui.selectable_value(&mut settings.language, "es".to_string(), "Español").changed() {
                                        *settings_changed = true;
                                    }
                                    if ui.selectable_value(&mut settings.language, "fr".to_string(), "Français").changed() {
                                        *settings_changed = true;
                                    }
                                });
                        });
                    });
                    
                    ui.separator();
                    
                    // Privacy & Logging
                    ui.collapsing("Privacy & Logging", |ui| {
                        if ui.checkbox(&mut settings.enable_crash_reports, "Enable crash reports").changed() {
                            *settings_changed = true;
                        }
                        
                        if ui.checkbox(&mut settings.enable_logging, "Enable debug logging").changed() {
                            *settings_changed = true;
                        }
                    });
                    
                    ui.separator();
                    
                    // Behavior settings
                    ui.collapsing("Behavior", |ui| {
                        if ui.checkbox(&mut settings.auto_close_downloads, "Auto-close completed downloads").changed() {
                            *settings_changed = true;
                        }
                    });
                    
                    ui.separator();
                    
                    // Developer settings
                    ui.collapsing("Developer", |ui| {
                        if ui.checkbox(&mut settings.dev_mode, "Enable developer mode").changed() {
                            *settings_changed = true;
                        }
                        ui.colored_label(
                            ui.style().visuals.weak_text_color(),
                            "Shows test tools and playground tab for development"
                        );
                    });
                    
                    ui.separator();
                    
                    // Reset button
                    if ui.button("Reset to Defaults").clicked() {
                        *settings = Settings::default();
                        self.temp_download_dir = settings.default_download_dir.to_string_lossy().to_string();
                        *settings_changed = true;
                    }
                });
        });
    }
}
