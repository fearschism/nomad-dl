use egui::{Margin, Rounding, Vec2};

/// Spacing and sizing constants for consistent UI layout
pub struct Spacing;

impl Spacing {
    // Base spacing units (in pixels)
    pub const UNIT: f32 = 4.0;                    // Base unit
    pub const XS: f32 = Self::UNIT;               // 4px
    pub const SM: f32 = Self::UNIT * 2.0;         // 8px  
    pub const MD: f32 = Self::UNIT * 3.0;         // 12px
    pub const LG: f32 = Self::UNIT * 4.0;         // 16px
    pub const XL: f32 = Self::UNIT * 6.0;         // 24px
    pub const XXL: f32 = Self::UNIT * 8.0;        // 32px
    
    // Margins for different contexts
    pub const MARGIN_TIGHT: Margin = Margin::same(Self::SM);
    pub const MARGIN_NORMAL: Margin = Margin::same(Self::MD);
    pub const MARGIN_LOOSE: Margin = Margin::same(Self::LG);
    pub const MARGIN_PANEL: Margin = Margin::same(Self::XL);
    
    // Vertical margins
    pub const MARGIN_VERTICAL_SM: Margin = Margin { left: 0.0, right: 0.0, top: Self::SM, bottom: Self::SM };
    pub const MARGIN_VERTICAL_MD: Margin = Margin { left: 0.0, right: 0.0, top: Self::MD, bottom: Self::MD };
    pub const MARGIN_VERTICAL_LG: Margin = Margin { left: 0.0, right: 0.0, top: Self::LG, bottom: Self::LG };
    
    // Horizontal margins
    pub const MARGIN_HORIZONTAL_SM: Margin = Margin { left: Self::SM, right: Self::SM, top: 0.0, bottom: 0.0 };
    pub const MARGIN_HORIZONTAL_MD: Margin = Margin { left: Self::MD, right: Self::MD, top: 0.0, bottom: 0.0 };
    pub const MARGIN_HORIZONTAL_LG: Margin = Margin { left: Self::LG, right: Self::LG, top: 0.0, bottom: 0.0 };
}

/// Sizing constants for UI elements
pub struct Sizing;

impl Sizing {
    // Button sizes
    pub const BUTTON_HEIGHT_SM: f32 = 28.0;
    pub const BUTTON_HEIGHT_MD: f32 = 36.0;
    pub const BUTTON_HEIGHT_LG: f32 = 44.0;
    
    pub const BUTTON_PADDING_SM: Vec2 = Vec2::new(Spacing::SM, Spacing::XS);
    pub const BUTTON_PADDING_MD: Vec2 = Vec2::new(Spacing::MD, Spacing::SM);
    pub const BUTTON_PADDING_LG: Vec2 = Vec2::new(Spacing::LG, Spacing::MD);
    
    // Icon sizes
    pub const ICON_XS: Vec2 = Vec2::splat(12.0);
    pub const ICON_SM: Vec2 = Vec2::splat(16.0);
    pub const ICON_MD: Vec2 = Vec2::splat(20.0);
    pub const ICON_LG: Vec2 = Vec2::splat(24.0);
    pub const ICON_XL: Vec2 = Vec2::splat(32.0);
    
    // Input field dimensions
    pub const INPUT_HEIGHT: f32 = 36.0;
    pub const INPUT_MIN_WIDTH: f32 = 120.0;
    
    // Panel dimensions
    pub const SIDEBAR_WIDTH: f32 = 240.0;
    pub const SIDEBAR_WIDTH_COLLAPSED: f32 = 60.0;
    pub const TOPBAR_HEIGHT: f32 = 48.0;
    pub const STATUSBAR_HEIGHT: f32 = 24.0;
    
    // Modal and dialog sizes
    pub const MODAL_MIN_WIDTH: f32 = 400.0;
    pub const MODAL_MAX_WIDTH: f32 = 800.0;
    pub const DIALOG_MIN_WIDTH: f32 = 320.0;
    
    // Minimum click/touch targets
    pub const MIN_TOUCH_TARGET: Vec2 = Vec2::splat(44.0);
}

/// Border radius constants for consistent rounded corners
pub struct BorderRadius;

impl BorderRadius {
    pub const NONE: Rounding = Rounding::ZERO;
    pub const SM: Rounding = Rounding::same(4.0);
    pub const MD: Rounding = Rounding::same(6.0);
    pub const LG: Rounding = Rounding::same(8.0);
    pub const XL: Rounding = Rounding::same(12.0);
    pub const FULL: Rounding = Rounding::same(999.0);  // Fully rounded (pills)
    
    // Specific component radii
    pub const BUTTON: Rounding = Self::MD;
    pub const INPUT: Rounding = Self::MD;
    pub const CARD: Rounding = Self::LG;
    pub const MODAL: Rounding = Self::XL;
    pub const PILL: Rounding = Self::FULL;
}

/// Z-index values for layering UI elements
pub struct ZIndex;

impl ZIndex {
    pub const BASE: i32 = 0;
    pub const DROPDOWN: i32 = 10;
    pub const STICKY: i32 = 20;
    pub const MODAL_BACKDROP: i32 = 30;
    pub const MODAL: i32 = 40;
    pub const TOOLTIP: i32 = 50;
    pub const NOTIFICATION: i32 = 60;
}

/// Animation and transition timing
pub struct Timing;

impl Timing {
    pub const INSTANT: f64 = 0.0;
    pub const FAST: f64 = 0.15;
    pub const NORMAL: f64 = 0.25;
    pub const SLOW: f64 = 0.4;
    
    // Easing curves (for future animation support)
    pub const EASE_IN: &'static str = "ease-in";
    pub const EASE_OUT: &'static str = "ease-out";
    pub const EASE_IN_OUT: &'static str = "ease-in-out";
}

/// Typography scale and line heights
pub struct Typography;

impl Typography {
    // Font sizes (in pixels)
    pub const SIZE_XS: f32 = 10.0;
    pub const SIZE_SM: f32 = 12.0;
    pub const SIZE_BASE: f32 = 14.0;
    pub const SIZE_LG: f32 = 16.0;
    pub const SIZE_XL: f32 = 18.0;
    pub const SIZE_2XL: f32 = 24.0;
    pub const SIZE_3XL: f32 = 30.0;
    pub const SIZE_4XL: f32 = 36.0;
    
    // Line heights (relative to font size)
    pub const LINE_HEIGHT_TIGHT: f32 = 1.2;
    pub const LINE_HEIGHT_NORMAL: f32 = 1.4;
    pub const LINE_HEIGHT_RELAXED: f32 = 1.6;
    
    // Letter spacing (in em units)
    pub const LETTER_SPACING_TIGHT: f32 = -0.01;
    pub const LETTER_SPACING_NORMAL: f32 = 0.0;
    pub const LETTER_SPACING_WIDE: f32 = 0.02;
}

/// Shadow definitions for depth and elevation
pub struct Shadows;

impl Shadows {
    // Shadow colors are handled in the theme colors
    // These are the blur and offset values
    
    pub const ELEVATION_1: (f32, Vec2) = (2.0, Vec2::new(0.0, 1.0));    // Buttons, cards
    pub const ELEVATION_2: (f32, Vec2) = (4.0, Vec2::new(0.0, 2.0));    // Dropdowns
    pub const ELEVATION_3: (f32, Vec2) = (8.0, Vec2::new(0.0, 4.0));    // Modals
    pub const ELEVATION_4: (f32, Vec2) = (16.0, Vec2::new(0.0, 8.0));   // Overlays
    pub const ELEVATION_5: (f32, Vec2) = (24.0, Vec2::new(0.0, 12.0));  // Maximum elevation
}

/// Grid system for layout consistency
pub struct Grid;

impl Grid {
    pub const COLUMNS: usize = 12;
    pub const GUTTER: f32 = Spacing::LG;
    
    // Breakpoints (for responsive design concepts)
    pub const BREAKPOINT_SM: f32 = 640.0;
    pub const BREAKPOINT_MD: f32 = 768.0;
    pub const BREAKPOINT_LG: f32 = 1024.0;
    pub const BREAKPOINT_XL: f32 = 1280.0;
}
