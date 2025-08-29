use eframe::egui;
use crate::theme::DesignTokens;

#[derive(Debug, Clone, PartialEq)]
pub enum TestType {
    DemoProgress,
    RealDownload,
    VideoDownload,
    PictureDownload,
    StressTestHeavy,
    StressTestMedium,
    StressTestMixed,
}

impl TestType {
    pub fn display_name(&self) -> &str {
        match self {
            TestType::DemoProgress => "📊 Demo Progress",
            TestType::RealDownload => "📁 Real Download Test",
            TestType::VideoDownload => "🎥 Video Download Test",
            TestType::PictureDownload => "🖼️ Picture Download Test",
            TestType::StressTestHeavy => "⚡ Heavy Load Stress Test (4x4GB)",
            TestType::StressTestMedium => "⚡ Medium Load Stress Test (5x100MB)",
            TestType::StressTestMixed => "⚡ Mixed Load Stress Test",
        }
    }

    pub fn description(&self) -> &str {
        match self {
            TestType::DemoProgress => "Shows a simulated download with progress statistics",
            TestType::RealDownload => "Downloads a real 1MB test file from httpbin.org",
            TestType::VideoDownload => "Downloads a real 1280x720 MP4 video (~1MB)",
            TestType::PictureDownload => "Downloads a real 1920x1080 JPEG image (~512KB)",
            TestType::StressTestHeavy => "Simulates downloading 4 large files (4GB each)",
            TestType::StressTestMedium => "Simulates downloading 5 medium files (100MB each)",
            TestType::StressTestMixed => "Simulates downloading mixed content (~2.8GB)",
        }
    }
}

pub struct TestDialog {
    open: bool,
    selected_test: Option<TestType>,
}

impl Default for TestDialog {
    fn default() -> Self {
        Self {
            open: false,
            selected_test: None,
        }
    }
}

impl TestDialog {
    pub fn open_dialog(&mut self) {
        self.open = true;
        self.selected_test = Some(TestType::DemoProgress); // Default selection
    }

    pub fn show(&mut self, ctx: &egui::Context, tokens: &DesignTokens) -> Option<TestType> {
        let mut result = None;

        if !self.open {
            return result;
        }

        // Modal background
        let screen_rect = ctx.screen_rect();
        let modal_size = egui::Vec2::new(500.0, 400.0);
        let modal_pos = egui::Pos2::new(
            (screen_rect.width() - modal_size.x) / 2.0,
            (screen_rect.height() - modal_size.y) / 2.0,
        );

        // Semi-transparent background
        egui::Area::new("modal_background".into())
            .fixed_pos(egui::Pos2::ZERO)
            .show(ctx, |ui| {
                ui.allocate_response(screen_rect.size(), egui::Sense::click());
                ui.painter().rect_filled(
                    screen_rect,
                    egui::Rounding::ZERO,
                    egui::Color32::from_black_alpha(128),
                );
            });

        // Dialog window
        egui::Window::new("🧪 Test Downloads")
            .fixed_pos(modal_pos)
            .fixed_size(modal_size)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.add_space(8.0);

                    ui.label("Select a test to run:");
                    ui.add_space(12.0);

                    // Test options with radio buttons
                    let test_options = [
                        TestType::DemoProgress,
                        TestType::RealDownload,
                        TestType::VideoDownload,
                        TestType::PictureDownload,
                        TestType::StressTestHeavy,
                        TestType::StressTestMedium,
                        TestType::StressTestMixed,
                    ];

                    egui::ScrollArea::vertical()
                        .max_height(250.0)
                        .show(ui, |ui| {
                            for test_type in &test_options {
                                let is_selected = self.selected_test.as_ref() == Some(test_type);
                                
                                ui.horizontal(|ui| {
                                    if ui.radio(is_selected, "").clicked() {
                                        self.selected_test = Some(test_type.clone());
                                    }
                                    
                                    ui.vertical(|ui| {
                                        ui.colored_label(tokens.text_primary, test_type.display_name());
                                        ui.colored_label(tokens.text_secondary, test_type.description());
                                    });
                                });
                                
                                ui.add_space(8.0);
                            }
                        });

                    ui.add_space(16.0);

                    // Action buttons
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Cancel").clicked() {
                                self.open = false;
                            }

                            if ui
                                .add_enabled(
                                    self.selected_test.is_some(),
                                    egui::Button::new("Run Test"),
                                )
                                .clicked()
                            {
                                if let Some(test_type) = self.selected_test.take() {
                                    result = Some(test_type);
                                    self.open = false;
                                }
                            }
                        });
                    });
                });
            });

        result
    }
}