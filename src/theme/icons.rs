//! Icon definitions for ICNX
//! 
//! This module provides icon constants using Unicode symbols and Font Awesome-style icons

use egui::RichText;

/// Icon constants using Unicode symbols
pub struct Icons;

impl Icons {
    // Navigation icons
    pub const DOWNLOAD: &'static str = "⬇";
    pub const SCRIPTS: &'static str = "📄";
    pub const PLAYGROUND: &'static str = "🛝";
    pub const HISTORY: &'static str = "📚";
    pub const SETTINGS: &'static str = "⚙";
    pub const NAVIGATION: &'static str = "🧭";
    pub const THEME: &'static str = "🎨";
    
    // Action icons
    pub const PLAY: &'static str = "▶";
    pub const PAUSE: &'static str = "⏸";
    pub const STOP: &'static str = "⏹";
    pub const REFRESH: &'static str = "🔄";
    pub const DELETE: &'static str = "🗑";
    pub const EDIT: &'static str = "✏";
    pub const SAVE: &'static str = "💾";
    pub const FOLDER: &'static str = "📁";
    pub const FILE: &'static str = "📄";
    
    // Status icons
    pub const SUCCESS: &'static str = "✅";
    pub const ERROR: &'static str = "❌";
    pub const WARNING: &'static str = "⚠";
    pub const INFO: &'static str = "ℹ";
    pub const LOADING: &'static str = "⏳";
    
    // UI icons
    pub const CHEVRON_RIGHT: &'static str = "▶";
    pub const CHEVRON_DOWN: &'static str = "▼";
    pub const CHEVRON_UP: &'static str = "▲";
    pub const CHEVRON_LEFT: &'static str = "◀";
    pub const PLUS: &'static str = "+";
    pub const MINUS: &'static str = "-";
    pub const CLOSE: &'static str = "×";
    pub const SEARCH: &'static str = "🔍";
    
    // Network icons
    pub const LINK: &'static str = "🔗";
    pub const GLOBE: &'static str = "🌐";
    pub const WIFI: &'static str = "📶";
    
    // Helper function to create icon text with size
    pub fn icon_text(icon: &str, size: f32) -> RichText {
        RichText::new(icon).size(size)
    }
    
    // Helper function to create icon with label
    pub fn icon_with_text(icon: &str, text: &str, icon_size: f32) -> String {
        format!("{} {}", icon, text)
    }
}

/// Extension trait for easier icon usage
pub trait IconExt {
    fn with_icon(self, icon: &str) -> String;
    fn icon_button(icon: &str, size: f32) -> RichText;
}

impl IconExt for &str {
    fn with_icon(self, icon: &str) -> String {
        format!("{} {}", icon, self)
    }
    
    fn icon_button(icon: &str, size: f32) -> RichText {
        RichText::new(icon).size(size)
    }
}

impl IconExt for String {
    fn with_icon(self, icon: &str) -> String {
        format!("{} {}", icon, self)
    }
    
    fn icon_button(icon: &str, size: f32) -> RichText {
        RichText::new(icon).size(size)
    }
}
