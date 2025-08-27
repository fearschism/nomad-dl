use egui::{Color32, FontId, Margin, Rounding, Stroke, Style, TextStyle, Vec2};
use super::colors::DarkTheme;
use super::spacing::{BorderRadius, Sizing, Spacing, Typography};

/// Complete design token system for ICNX
/// Inspired by Rerun's approach but tailored for ICNX's needs
#[derive(Debug, Clone)]
pub struct DesignTokens {
    // Core colors
    pub background_primary: Color32,
    pub background_secondary: Color32,
    pub background_tertiary: Color32,
    pub background_elevated: Color32,
    
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_tertiary: Color32,
    pub text_disabled: Color32,
    
    pub border_primary: Color32,
    pub border_secondary: Color32,
    pub border_focus: Color32,
    
    pub interactive_hover: Color32,
    pub interactive_active: Color32,
    pub interactive_selected: Color32,
    
    // Semantic colors
    pub success_color: Color32,
    pub warning_color: Color32,
    pub error_color: Color32,
    pub info_color: Color32,
    pub accent_color: Color32,
    
    // UI Component specific
    pub button_primary_bg: Color32,
    pub button_primary_text: Color32,
    pub button_secondary_bg: Color32,
    pub button_secondary_text: Color32,
    pub button_danger_bg: Color32,
    pub button_danger_text: Color32,
    
    pub input_bg: Color32,
    pub input_border: Color32,
    pub input_text: Color32,
    pub input_placeholder: Color32,
    
    pub tab_active_bg: Color32,
    pub tab_active_text: Color32,
    pub tab_inactive_bg: Color32,
    pub tab_inactive_text: Color32,
    
    pub panel_bg: Color32,
    pub panel_border: Color32,
    pub panel_title_text: Color32,
    
    pub tooltip_bg: Color32,
    pub tooltip_text: Color32,
    pub tooltip_border: Color32,
    
    pub shadow_color: Color32,
    
    // Layout and spacing
    pub button_corner_radius: Rounding,
    pub input_corner_radius: Rounding,
    pub panel_corner_radius: Rounding,
    pub modal_corner_radius: Rounding,
    
    pub button_padding: Vec2,
    pub input_padding: Vec2,
    pub panel_margin: Margin,
    
    // Typography
    pub font_size_small: f32,
    pub font_size_body: f32,
    pub font_size_heading: f32,
    pub font_size_title: f32,
    
    // Interactive elements
    pub button_height: f32,
    pub input_height: f32,
    pub icon_size: Vec2,
    
    // Sidebar and layout
    pub sidebar_width: f32,
    pub topbar_height: f32,
}

impl DesignTokens {
    /// Create dark theme design tokens
    pub fn dark_theme() -> Self {
        Self {
            // Core colors
            background_primary: DarkTheme::BACKGROUND_PRIMARY,
            background_secondary: DarkTheme::BACKGROUND_SECONDARY,
            background_tertiary: DarkTheme::BACKGROUND_TERTIARY,
            background_elevated: DarkTheme::BACKGROUND_ELEVATED,
            
            text_primary: DarkTheme::TEXT_PRIMARY,
            text_secondary: DarkTheme::TEXT_SECONDARY,
            text_tertiary: DarkTheme::TEXT_TERTIARY,
            text_disabled: DarkTheme::TEXT_DISABLED,
            
            border_primary: DarkTheme::BORDER_PRIMARY,
            border_secondary: DarkTheme::BORDER_SECONDARY,
            border_focus: DarkTheme::BORDER_FOCUS,
            
            interactive_hover: DarkTheme::INTERACTIVE_HOVER,
            interactive_active: DarkTheme::INTERACTIVE_ACTIVE,
            interactive_selected: DarkTheme::INTERACTIVE_SELECTED,
            
            // Semantic colors
            success_color: DarkTheme::SUCCESS,
            warning_color: DarkTheme::WARNING,
            error_color: DarkTheme::ERROR,
            info_color: DarkTheme::INFO,
            accent_color: DarkTheme::ACCENT,
            
            // Button colors
            button_primary_bg: DarkTheme::ACCENT,
            button_primary_text: Color32::WHITE,
            button_secondary_bg: DarkTheme::BACKGROUND_TERTIARY,
            button_secondary_text: DarkTheme::TEXT_PRIMARY,
            button_danger_bg: DarkTheme::ERROR,
            button_danger_text: Color32::WHITE,
            
            // Input colors
            input_bg: DarkTheme::BACKGROUND_TERTIARY,
            input_border: DarkTheme::BORDER_PRIMARY,
            input_text: DarkTheme::TEXT_PRIMARY,
            input_placeholder: DarkTheme::TEXT_TERTIARY,
            
            // Tab colors
            tab_active_bg: DarkTheme::INTERACTIVE_SELECTED,
            tab_active_text: DarkTheme::TEXT_PRIMARY,
            tab_inactive_bg: Color32::TRANSPARENT,
            tab_inactive_text: DarkTheme::TEXT_SECONDARY,
            
            // Panel colors
            panel_bg: DarkTheme::BACKGROUND_SECONDARY,
            panel_border: DarkTheme::BORDER_SECONDARY,
            panel_title_text: DarkTheme::TEXT_PRIMARY,
            
            // Tooltip colors
            tooltip_bg: DarkTheme::BACKGROUND_ELEVATED,
            tooltip_text: DarkTheme::TEXT_PRIMARY,
            tooltip_border: DarkTheme::BORDER_PRIMARY,
            
            shadow_color: DarkTheme::SHADOW,
            
            // Layout
            button_corner_radius: BorderRadius::BUTTON,
            input_corner_radius: BorderRadius::INPUT,
            panel_corner_radius: BorderRadius::CARD,
            modal_corner_radius: BorderRadius::MODAL,
            
            button_padding: Sizing::BUTTON_PADDING_MD,
            input_padding: Vec2::new(Spacing::MD, Spacing::SM),
            panel_margin: Spacing::MARGIN_NORMAL,
            
            // Typography
            font_size_small: Typography::SIZE_SM,
            font_size_body: Typography::SIZE_BASE,
            font_size_heading: Typography::SIZE_LG,
            font_size_title: Typography::SIZE_2XL,
            
            // Interactive
            button_height: Sizing::BUTTON_HEIGHT_MD,
            input_height: Sizing::INPUT_HEIGHT,
            icon_size: Sizing::ICON_MD,
            
            // Layout
            sidebar_width: Sizing::SIDEBAR_WIDTH,
            topbar_height: Sizing::TOPBAR_HEIGHT,
        }
    }
    
    /// Apply these design tokens to an egui Style
    pub fn apply_to_style(&self, style: &mut Style) {
        // Set up text styles
        self.apply_text_styles(style);
        
        // Set up spacing
        self.apply_spacing(style);
        
        // Set up colors and visuals
        self.apply_visuals(style);
    }
    
    fn apply_text_styles(&self, style: &mut Style) {
        // Font sizes based on our typography scale
        style.text_styles.insert(
            TextStyle::Small,
            FontId::proportional(self.font_size_small),
        );
        style.text_styles.insert(
            TextStyle::Body,
            FontId::proportional(self.font_size_body),
        );
        style.text_styles.insert(
            TextStyle::Button,
            FontId::proportional(self.font_size_body),
        );
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::proportional(self.font_size_heading),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::monospace(self.font_size_body),
        );
        
        // Custom text styles for ICNX
        style.text_styles.insert(
            TextStyle::Name("title".into()),
            FontId::proportional(self.font_size_title),
        );
        style.text_styles.insert(
            TextStyle::Name("caption".into()),
            FontId::proportional(self.font_size_small),
        );
    }
    
    fn apply_spacing(&self, style: &mut Style) {
        // Button styling
        style.spacing.button_padding = self.button_padding;
        style.spacing.item_spacing = Vec2::new(Spacing::SM, Spacing::SM);
        style.spacing.interact_size = Vec2::new(0.0, self.button_height);
        style.spacing.menu_margin = self.panel_margin;
        
        // Indentation and scrollbars
        style.spacing.indent = Spacing::LG;
        style.spacing.scroll.bar_width = 8.0;
        style.spacing.scroll.bar_inner_margin = 2.0;
        style.spacing.scroll.bar_outer_margin = 2.0;
        
        // Tooltips
        style.spacing.tooltip_width = 400.0;
    }
    
    fn apply_visuals(&self, style: &mut Style) {
        let visuals = &mut style.visuals;
        
        // Basic colors
        visuals.dark_mode = true; // We're using dark theme for now
        visuals.panel_fill = self.panel_bg;
        visuals.window_fill = self.background_elevated;
        visuals.faint_bg_color = self.background_tertiary;
        visuals.extreme_bg_color = self.background_secondary;
        
        // Text colors
        // Note: egui handles text color differently - it's mostly set per widget
        
        // Interactive widget states
        visuals.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
        visuals.widgets.noninteractive.weak_bg_fill = self.panel_bg;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.border_secondary);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text_secondary);
        
        visuals.widgets.inactive.bg_fill = self.background_tertiary;
        visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.border_primary);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text_primary);
        
        visuals.widgets.hovered.bg_fill = self.interactive_hover;
        visuals.widgets.hovered.weak_bg_fill = self.interactive_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.border_focus);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.hovered.expansion = 1.0;
        
        visuals.widgets.active.bg_fill = self.interactive_active;
        visuals.widgets.active.weak_bg_fill = self.interactive_active;
        visuals.widgets.active.bg_stroke = Stroke::new(2.0, self.border_focus);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.active.expansion = 1.0;
        
        visuals.widgets.open.bg_fill = self.interactive_selected;
        visuals.widgets.open.weak_bg_fill = self.interactive_selected;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0, self.border_focus);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.open.expansion = 0.0;
        
        // Selection
        visuals.selection.bg_fill = self.interactive_selected;
        visuals.selection.stroke = Stroke::new(2.0, self.border_focus);
        
        // Corner radius - using proper field names
        visuals.widgets.noninteractive.rounding = self.input_corner_radius;
        visuals.widgets.inactive.rounding = self.button_corner_radius;
        visuals.widgets.hovered.rounding = self.button_corner_radius;
        visuals.widgets.active.rounding = self.button_corner_radius;
        visuals.widgets.open.rounding = self.button_corner_radius;
        
        // Shadows
        visuals.popup_shadow = egui::epaint::Shadow {
            offset: Vec2::new(0.0, 4.0),
            blur: 8.0,
            spread: 0.0,
            color: self.shadow_color,
        };
        visuals.window_shadow = visuals.popup_shadow;
        
        // Error and warning colors
        visuals.error_fg_color = self.error_color;
        visuals.warn_fg_color = self.warning_color;
        
        // Hyperlinks
        visuals.hyperlink_color = self.accent_color;
        
        // Text cursor color
        // Note: text_edit_bg_color might not exist in this egui version
        
        // Disable button frame for a cleaner look
        visuals.button_frame = true;
        
        // Disable striped tables
        visuals.striped = false;
        
        // Image loading
        visuals.image_loading_spinners = true;
    }
    
    /// Create a frame with panel styling
    pub fn panel_frame(&self) -> egui::Frame {
        egui::Frame {
            fill: self.panel_bg,
            stroke: Stroke::new(1.0, self.panel_border),
            rounding: self.panel_corner_radius,
            inner_margin: self.panel_margin,
            ..Default::default()
        }
    }
    
    /// Create a frame with card styling
    pub fn card_frame(&self) -> egui::Frame {
        egui::Frame {
            fill: self.background_elevated,
            stroke: Stroke::new(1.0, self.border_primary),
            rounding: self.panel_corner_radius,
            inner_margin: self.panel_margin,
            shadow: egui::epaint::Shadow {
                offset: Vec2::new(0.0, 2.0),
                blur: 4.0,
                spread: 0.0,
                color: self.shadow_color,
            },
            ..Default::default()
        }
    }
    
    /// Create a frame for modals and dialogs
    pub fn modal_frame(&self) -> egui::Frame {
        egui::Frame {
            fill: self.background_elevated,
            stroke: Stroke::new(1.0, self.border_primary),
            rounding: self.modal_corner_radius,
            inner_margin: Margin::same(Spacing::XL),
            shadow: egui::epaint::Shadow {
                offset: Vec2::new(0.0, 8.0),
                blur: 16.0,
                spread: 0.0,
                color: self.shadow_color,
            },
            ..Default::default()
        }
    }
}
