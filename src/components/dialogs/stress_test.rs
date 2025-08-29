use eframe::egui;

#[derive(Debug, Clone)]
pub enum StressTestType {
    HeavyLoad4x4GB,
    MediumLoad5x100MB,
    MixedLoad,
}

impl StressTestType {
    pub fn display_name(&self) -> &str {
        match self {
            StressTestType::HeavyLoad4x4GB => "Heavy Load: 16GB Video Archive",
            StressTestType::MediumLoad5x100MB => "Medium Load: 500MB Sample Pack", 
            StressTestType::MixedLoad => "Mixed Load: Large Software Bundle",
        }
    }
    
    pub fn description(&self) -> &str {
        match self {
            StressTestType::HeavyLoad4x4GB => "Simulates downloading a 16GB archive containing 4K videos with realistic network variations",
            StressTestType::MediumLoad5x100MB => "Simulates downloading a 500MB video pack with steady progress and occasional hiccups",
            StressTestType::MixedLoad => "Simulates downloading a large software bundle with hundreds of files of varying sizes",
        }
    }
}

pub struct StressTestDialog {
    pub open: bool,
    pub selected_test: Option<StressTestType>,
}

impl Default for StressTestDialog {
    fn default() -> Self {
        Self {
            open: false,
            selected_test: None,
        }
    }
}

impl StressTestDialog {
    pub fn show(&mut self, ctx: &egui::Context, tokens: &crate::theme::DesignTokens) -> Option<StressTestType> {
        if !self.open {
            return None;
        }

        let mut selected_test = None;

        egui::Window::new("🧪 Stress Test Downloads")
            .collapsible(false)
            .resizable(false)
            .default_width(500.0)
            .default_height(350.0)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.heading("Choose Stress Test Scenario");
                    ui.add_space(8.0);
                    
                    ui.label("Select a stress test to simulate different download scenarios:");
                    ui.add_space(16.0);
                    
                    // Test scenario options
                    let scenarios = [
                        StressTestType::HeavyLoad4x4GB,
                        StressTestType::MediumLoad5x100MB,
                        StressTestType::MixedLoad,
                    ];
                    
                    for scenario in &scenarios {
                        self.render_scenario_option(ui, scenario, tokens);
                        ui.add_space(8.0);
                    }
                    
                    ui.add_space(16.0);
                    
                    // Bottom buttons
                    ui.horizontal(|ui| {
                        if ui.button("❌ Cancel").clicked() {
                            self.open = false;
                        }
                        
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if self.selected_test.is_some() {
                                if ui.button("🚀 Start Stress Test").clicked() {
                                    self.open = false;
                                    selected_test = self.selected_test.clone();
                                }
                            }
                        });
                    });
                });
            });

        selected_test
    }
    
    fn render_scenario_option(&mut self, ui: &mut egui::Ui, scenario: &StressTestType, tokens: &crate::theme::DesignTokens) {
        let is_selected = if let Some(ref selected) = self.selected_test {
            std::mem::discriminant(selected) == std::mem::discriminant(scenario)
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
                // Radio button
                let radio_selected = is_selected;
                if ui.radio(radio_selected, "").clicked() {
                    self.selected_test = Some(scenario.clone());
                }
                
                ui.add_space(8.0);
                
                ui.vertical(|ui| {
                    // Scenario name
                    ui.colored_label(
                        tokens.text_primary,
                        egui::RichText::new(scenario.display_name()).strong().size(14.0)
                    );
                    
                    ui.add_space(4.0);
                    
                    // Description
                    ui.colored_label(
                        tokens.text_secondary,
                        scenario.description()
                    );
                });
            });
        }).response;

        // Handle selection on card click
        if response.clicked() {
            self.selected_test = Some(scenario.clone());
        }
    }

    pub fn open_dialog(&mut self) {
        self.selected_test = None;
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.selected_test = None;
    }
}