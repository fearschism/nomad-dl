use eframe::egui;
use crate::core::script_detector::ScriptInfo;

pub struct ScriptPickerDialog {
    pub open: bool,
    pub scripts: Vec<ScriptInfo>,
    pub url: String,
    pub selected_script: Option<ScriptInfo>,
}

impl Default for ScriptPickerDialog {
    fn default() -> Self {
        Self {
            open: false,
            scripts: Vec::new(),
            url: String::new(),
            selected_script: None,
        }
    }
}

impl ScriptPickerDialog {
    pub fn show(&mut self, ctx: &egui::Context, tokens: &crate::theme::DesignTokens) -> Option<ScriptInfo> {
        if !self.open {
            return None;
        }

        let mut selected_script = None;

        egui::Window::new("🧩 Choose Script")
            .collapsible(false)
            .resizable(true)
            .default_width(600.0)
            .default_height(400.0)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    // Header with URL
                    ui.heading("Multiple scripts found for this URL");
                    ui.add_space(8.0);
                    
                    // Show the URL in a subtle frame
                    let url_frame = egui::Frame::none()
                        .fill(tokens.panel_bg)
                        .stroke(egui::Stroke::new(1.0, tokens.border_primary))
                        .rounding(tokens.panel_corner_radius)
                        .inner_margin(egui::Margin::same(8.0));
                    
                    url_frame.show(ui, |ui| {
                        ui.label(format!("🌐 {}", self.url));
                    });
                    
                    ui.add_space(16.0);
                    
                    // Scripts list
                    ui.label(format!("Found {} compatible script{}:", 
                        self.scripts.len(),
                        if self.scripts.len() == 1 { "" } else { "s" }
                    ));
                    
                    ui.add_space(8.0);
                    
                    // Scrollable area for scripts
                    egui::ScrollArea::vertical()
                        .max_height(250.0)
                        .show(ui, |ui| {
                            for script in self.scripts.clone() {
                                self.render_script_card(ui, &script, &mut selected_script, tokens);
                            }
                        });
                    
                    ui.add_space(16.0);
                    
                    // Bottom buttons
                    ui.horizontal(|ui| {
                        if ui.button("❌ Cancel").clicked() {
                            self.open = false;
                        }
                        
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if self.selected_script.is_some() {
                                if ui.button("✅ Use Selected Script").clicked() {
                                    self.open = false;
                                    selected_script = self.selected_script.clone();
                                }
                            }
                        });
                    });
                });
            });

        selected_script
    }

    fn render_script_card(&mut self, ui: &mut egui::Ui, script: &ScriptInfo, _selected_script: &mut Option<ScriptInfo>, tokens: &crate::theme::DesignTokens) {
        // Check if this script is currently selected
        let is_selected = if let Some(ref selected) = self.selected_script {
            selected.dir == script.dir
        } else {
            false
        };

        let card_frame = egui::Frame::none()
            .fill(if is_selected { tokens.accent_color.gamma_multiply(0.1) } else { tokens.panel_bg })
            .stroke(if is_selected { 
                egui::Stroke::new(2.0, tokens.accent_color) 
            } else { 
                egui::Stroke::new(1.0, tokens.border_primary) 
            })
            .rounding(tokens.panel_corner_radius)
            .inner_margin(egui::Margin::same(12.0));

        let response = card_frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                // Radio button for selection
                let radio_selected = is_selected;
                if ui.radio(radio_selected, "").clicked() {
                    self.selected_script = Some(script.clone());
                }
                
                ui.add_space(8.0);
                
                // Icon
                if let Some(ref icon) = script.icon {
                    ui.label(egui::RichText::new(icon).size(24.0));
                } else {
                    ui.label(egui::RichText::new("📄").size(24.0));
                }
                
                ui.add_space(12.0);
                
                // Script info
                ui.vertical(|ui| {
                    // Name and version
                    ui.horizontal(|ui| {
                        ui.colored_label(
                            tokens.text_primary,
                            egui::RichText::new(&script.name).strong().size(16.0)
                        );
                        
                        ui.colored_label(
                            tokens.text_tertiary,
                            format!("v{}", script.version)
                        );
                    });
                    
                    // Description
                    if !script.description.is_empty() {
                        ui.colored_label(
                            tokens.text_secondary,
                            &script.description
                        );
                    }
                    
                    ui.add_space(4.0);
                    
                    // Metadata row
                    ui.horizontal(|ui| {
                        // Author
                        ui.colored_label(
                            tokens.text_tertiary,
                            format!("👤 {}", script.author)
                        );
                        
                        ui.separator();
                        
                        // Category
                        if let Some(ref category) = script.category {
                            ui.colored_label(
                                tokens.text_tertiary,
                                format!("📁 {}", category)
                            );
                            ui.separator();
                        }
                        
                        // Supported domains
                        if let Some(ref domains) = script.supported_domains {
                            let domain_text: String = if domains.len() > 2 {
                                format!("🌐 {} +{} more", domains[0], domains.len() - 1)
                            } else {
                                format!("🌐 {}", domains.join(", "))
                            };
                            
                            ui.colored_label(
                                tokens.text_tertiary,
                                domain_text
                            );
                        }
                    });
                    
                    // Tags (if any)
                    if let Some(ref tags) = script.tags {
                        if !tags.is_empty() {
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for tag in tags.iter().take(5) { // Limit to 5 tags
                                    let tag_frame = egui::Frame::none()
                                        .fill(tokens.accent_color.gamma_multiply(0.1))
                                        .stroke(egui::Stroke::new(1.0, tokens.accent_color.gamma_multiply(0.3)))
                                        .rounding(egui::Rounding::same(12.0))
                                        .inner_margin(egui::Margin::symmetric(6.0, 2.0));
                                    
                                    tag_frame.show(ui, |ui| {
                                        ui.colored_label(
                                            tokens.accent_color,
                                            egui::RichText::new(tag).size(11.0)
                                        );
                                    });
                                }
                                
                                if tags.len() > 5 {
                                    ui.colored_label(
                                        tokens.text_tertiary,
                                        format!("+{} more", tags.len() - 5)
                                    );
                                }
                            });
                        }
                    }
                });
            });
        }).response;

        // Handle selection on card click (excluding radio button area)
        if response.clicked() {
            self.selected_script = Some(script.clone());
        }

        ui.add_space(8.0);
    }

    pub fn open_for_url(&mut self, url: String, scripts: Vec<ScriptInfo>) {
        self.url = url;
        self.scripts = scripts;
        self.selected_script = None;
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.scripts.clear();
        self.url.clear();
        self.selected_script = None;
    }
}
