use eframe::egui;

use crate::events::{AppEvent, EventSystem, Tab, Toast, ToastLevel};
use crate::data::{Settings, Theme, load_settings, save_settings};
use crate::theme::{self, Icons, IconExt};
use crate::tabs::{
    quick_download::QuickDownloadTab,
    installed_scripts::InstalledScriptsTab,
    playground::PlaygroundTab,
    download_history::DownloadHistoryTab,
    settings::SettingsTab,
};

pub struct IcnxApp {
    // Core state
    active_tab: Tab,
    settings: Settings,
    
    // Tab implementations
    quick_download: QuickDownloadTab,
    installed_scripts: InstalledScriptsTab,
    playground: PlaygroundTab,
    download_history: DownloadHistoryTab,
    settings_tab: SettingsTab,
    
    // Event system
    event_system: EventSystem,
    
    // UI state
    toasts: Vec<Toast>,
    
    // Async runtime handle
    runtime: tokio::runtime::Runtime,
}

impl IcnxApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Load settings and apply theme
        let settings = load_settings();
        apply_theme(&cc.egui_ctx, &settings.theme);
        
        // Create async runtime
        let runtime = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
        
        // Create event system
        let event_system = EventSystem::new();
        
        // Initialize tabs
        let quick_download = QuickDownloadTab::new(event_system.sender.clone());
        let installed_scripts = InstalledScriptsTab::new(event_system.sender.clone());
        let playground = PlaygroundTab::new(event_system.sender.clone());
        let download_history = DownloadHistoryTab::new();
        let settings_tab = SettingsTab::new();
        
        Self {
            active_tab: Tab::QuickDownload,
            settings,
            quick_download,
            installed_scripts,
            playground,
            download_history,
            settings_tab,
            event_system,
            toasts: Vec::new(),
            runtime,
        }
    }
    
    fn handle_events(&mut self, ctx: &egui::Context) {
        // Process all pending events
        while let Ok(event) = self.event_system.receiver.try_recv() {
            match event {
                AppEvent::NavigateToTab { tab } => {
                    self.active_tab = tab;
                }
                AppEvent::ShowToast { message, level } => {
                    self.toasts.push(Toast::new(message, level));
                }
                AppEvent::ShowError { title, message } => {
                    self.toasts.push(Toast::new(format!("{}: {}", title, message), ToastLevel::Error));
                }
                AppEvent::DownloadProgress { url, progress } => {
                    self.quick_download.update_progress(url, progress);
                }
                AppEvent::DownloadComplete { url, path } => {
                    self.quick_download.handle_download_complete(url, path);
                }
                AppEvent::DownloadFailed { url, error } => {
                    self.quick_download.handle_download_failed(url, error);
                }
                AppEvent::ScrapeItem { item } => {
                    self.playground.handle_scrape_item(item);
                }
                AppEvent::ScrapeDone { payload } => {
                    self.playground.handle_scrape_done(payload);
                }
            }
        }
        
        // Remove expired toasts
        self.toasts.retain(|toast| !toast.is_expired());
        
        // Request repaint if we have toasts
        if !self.toasts.is_empty() {
            ctx.request_repaint();
        }
    }
    
    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            // Make font smaller for sidebar
            ui.style_mut().override_text_style = Some(egui::TextStyle::Body);
            ui.style_mut().text_styles.get_mut(&egui::TextStyle::Body).unwrap().size = 12.0;
            
            ui.heading("ICNX");
            ui.separator();
            
            // Navigation buttons with icons
            if ui.selectable_label(self.active_tab == Tab::QuickDownload, 
                format!("{} Quick Download", Icons::DOWNLOAD)).clicked() {
                self.active_tab = Tab::QuickDownload;
            }
            
            if ui.selectable_label(self.active_tab == Tab::InstalledScripts, 
                format!("{} Scripts", Icons::SCRIPTS)).clicked() {
                self.active_tab = Tab::InstalledScripts;
            }
            
            if ui.selectable_label(self.active_tab == Tab::Playground, 
                format!("{} Playground", Icons::PLAYGROUND)).clicked() {
                self.active_tab = Tab::Playground;
            }
            
            if ui.selectable_label(self.active_tab == Tab::DownloadHistory, 
                format!("{} History", Icons::HISTORY)).clicked() {
                self.active_tab = Tab::DownloadHistory;
            }
            
            ui.separator();
            
            if ui.selectable_label(self.active_tab == Tab::Settings, 
                format!("{} Settings", Icons::SETTINGS)).clicked() {
                self.active_tab = Tab::Settings;
            }
        });
    }
    
    fn render_main_content(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        match self.active_tab {
            Tab::QuickDownload => {
                self.quick_download.show(ui, ctx);
            }
            Tab::InstalledScripts => {
                self.installed_scripts.show(ui, ctx);
            }
            Tab::Playground => {
                self.playground.show(ui, ctx);
            }
            Tab::DownloadHistory => {
                self.download_history.show(ui, ctx);
            }
            Tab::Settings => {
                let mut settings_changed = false;
                self.settings_tab.show(ui, ctx, &mut self.settings, &mut settings_changed);
                
                if settings_changed {
                    // Apply theme change immediately
                    apply_theme(ctx, &self.settings.theme);
                    
                    // Save settings
                    if let Err(e) = save_settings(&self.settings) {
                        self.toasts.push(Toast::new(format!("Failed to save settings: {}", e), ToastLevel::Error));
                    }
                }
            }
            _ => {
                ui.centered_and_justified(|ui| {
                    ui.heading("Coming Soon");
                });
            }
        }
    }
    
    fn render_toasts(&mut self, ctx: &egui::Context) {
        for (i, toast) in self.toasts.iter().enumerate() {
            let window_title = format!("toast_{}", i);
            
            egui::Window::new(&window_title)
                .title_bar(false)
                .resizable(false)
                .collapsible(false)
                .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-10.0, 10.0 + i as f32 * 60.0))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        // Color based on toast level
                        let color = match toast.level {
                            ToastLevel::Info => egui::Color32::BLUE,
                            ToastLevel::Success => egui::Color32::GREEN,
                            ToastLevel::Warning => egui::Color32::YELLOW,
                            ToastLevel::Error => egui::Color32::RED,
                        };
                        
                        ui.colored_label(color, &toast.message);
                    });
                });
        }
    }
}

impl eframe::App for IcnxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Handle events first
        self.handle_events(ctx);
        
        // Main UI
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                // Sidebar - fixed width
                ui.vertical(|ui| {
                    ui.set_width(180.0); // Reduced width slightly due to smaller font
                    ui.set_height(ui.available_height()); // Take full height
                    self.render_sidebar(ui);
                });
                
                ui.separator();
                
                // Main content area - take remaining space and full height
                ui.vertical(|ui| {
                    ui.set_height(ui.available_height()); // Take full height
                    self.render_main_content(ui, ctx);
                });
            });
        });
        
        // Render toasts on top
        self.render_toasts(ctx);
    }
}

fn apply_theme(ctx: &egui::Context, theme: &Theme) {
    // Our theme system is already applied in main.rs through theme::apply_theme()
    // Here we just need to set the appropriate visual theme for egui's context
    match theme {
        Theme::Dark => ctx.set_visuals(egui::Visuals::dark()),
        Theme::Light => ctx.set_visuals(egui::Visuals::light()),
    }
}
