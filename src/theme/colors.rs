use egui::Color32;

/// Color palette for ICNX application
/// Inspired by modern design systems with dark/light theme support
pub struct IcnxColors;

impl IcnxColors {
    // Primary Brand Colors
    pub const PRIMARY_50: Color32 = Color32::from_rgb(240, 249, 255);
    pub const PRIMARY_100: Color32 = Color32::from_rgb(224, 242, 254);
    pub const PRIMARY_200: Color32 = Color32::from_rgb(186, 230, 253);
    pub const PRIMARY_300: Color32 = Color32::from_rgb(125, 211, 252);
    pub const PRIMARY_400: Color32 = Color32::from_rgb(56, 189, 248);
    pub const PRIMARY_500: Color32 = Color32::from_rgb(14, 165, 233);
    pub const PRIMARY_600: Color32 = Color32::from_rgb(2, 132, 199);
    pub const PRIMARY_700: Color32 = Color32::from_rgb(3, 105, 161);
    pub const PRIMARY_800: Color32 = Color32::from_rgb(7, 89, 133);
    pub const PRIMARY_900: Color32 = Color32::from_rgb(12, 74, 110);

    // Neutral Grays for Dark Theme
    pub const GRAY_50: Color32 = Color32::from_rgb(249, 250, 251);
    pub const GRAY_100: Color32 = Color32::from_rgb(243, 244, 246);
    pub const GRAY_200: Color32 = Color32::from_rgb(229, 231, 235);
    pub const GRAY_300: Color32 = Color32::from_rgb(209, 213, 219);
    pub const GRAY_400: Color32 = Color32::from_rgb(156, 163, 175);
    pub const GRAY_500: Color32 = Color32::from_rgb(107, 114, 128);
    pub const GRAY_600: Color32 = Color32::from_rgb(75, 85, 99);
    pub const GRAY_700: Color32 = Color32::from_rgb(55, 65, 81);
    pub const GRAY_800: Color32 = Color32::from_rgb(31, 41, 55);
    pub const GRAY_900: Color32 = Color32::from_rgb(17, 24, 39);

    // Semantic Colors
    pub const SUCCESS_400: Color32 = Color32::from_rgb(74, 222, 128);
    pub const SUCCESS_500: Color32 = Color32::from_rgb(34, 197, 94);
    pub const SUCCESS_600: Color32 = Color32::from_rgb(22, 163, 74);

    pub const WARNING_400: Color32 = Color32::from_rgb(251, 191, 36);
    pub const WARNING_500: Color32 = Color32::from_rgb(245, 158, 11);
    pub const WARNING_600: Color32 = Color32::from_rgb(217, 119, 6);

    pub const ERROR_400: Color32 = Color32::from_rgb(248, 113, 113);
    pub const ERROR_500: Color32 = Color32::from_rgb(239, 68, 68);
    pub const ERROR_600: Color32 = Color32::from_rgb(220, 38, 38);

    pub const INFO_400: Color32 = Color32::from_rgb(96, 165, 250);
    pub const INFO_500: Color32 = Color32::from_rgb(59, 130, 246);
    pub const INFO_600: Color32 = Color32::from_rgb(37, 99, 235);
}

/// Dark theme color scheme for ICNX
pub struct DarkTheme;

impl DarkTheme {
    // Backgrounds
    pub const BACKGROUND_PRIMARY: Color32 = Color32::from_rgb(15, 18, 25); // Very dark blue-gray
    pub const BACKGROUND_SECONDARY: Color32 = Color32::from_rgb(20, 24, 32); // Slightly lighter
    pub const BACKGROUND_TERTIARY: Color32 = Color32::from_rgb(25, 30, 40); // Panel backgrounds
    pub const BACKGROUND_ELEVATED: Color32 = Color32::from_rgb(30, 36, 48); // Modals, dropdowns

    // Text Colors
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(248, 250, 252); // Main text
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(203, 213, 225); // Secondary text
    pub const TEXT_TERTIARY: Color32 = Color32::from_rgb(148, 163, 184); // Subdued text
    pub const TEXT_DISABLED: Color32 = Color32::from_rgb(100, 116, 139); // Disabled state

    // Borders and Strokes
    pub const BORDER_PRIMARY: Color32 = Color32::from_rgb(45, 55, 72); // Main borders
    pub const BORDER_SECONDARY: Color32 = Color32::from_rgb(35, 42, 55); // Subtle borders
    pub const BORDER_FOCUS: Color32 = IcnxColors::PRIMARY_500; // Focus indicators

    // Interactive States
    pub const INTERACTIVE_HOVER: Color32 = Color32::from_rgb(40, 48, 64); // Hover state
    pub const INTERACTIVE_ACTIVE: Color32 = Color32::from_rgb(50, 60, 80); // Active/pressed state
    pub const INTERACTIVE_SELECTED: Color32 = Color32::from_rgb(25, 85, 140); // Selected state

    // Status Colors (adapted for dark theme)
    pub const SUCCESS: Color32 = IcnxColors::SUCCESS_400;
    pub const WARNING: Color32 = IcnxColors::WARNING_400;
    pub const ERROR: Color32 = IcnxColors::ERROR_400;
    pub const INFO: Color32 = IcnxColors::INFO_400;

    // Special Purpose
    pub const ACCENT: Color32 = IcnxColors::PRIMARY_400; // Accent color
    pub const SHADOW: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 80); // Drop shadows
}

/// Light theme color scheme for ICNX
pub struct LightTheme;

impl LightTheme {
    // Backgrounds
    pub const BACKGROUND_PRIMARY: Color32 = Color32::from_rgb(255, 255, 255); // Pure white
    pub const BACKGROUND_SECONDARY: Color32 = Color32::from_rgb(248, 250, 252); // Slight gray
    pub const BACKGROUND_TERTIARY: Color32 = Color32::from_rgb(241, 245, 249); // Panel backgrounds
    pub const BACKGROUND_ELEVATED: Color32 = Color32::from_rgb(255, 255, 255); // Modals, dropdowns (with shadow)

    // Text Colors
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(15, 23, 42); // Main text
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(51, 65, 85); // Secondary text
    pub const TEXT_TERTIARY: Color32 = Color32::from_rgb(100, 116, 139); // Subdued text
    pub const TEXT_DISABLED: Color32 = Color32::from_rgb(148, 163, 184); // Disabled state

    // Borders and Strokes
    pub const BORDER_PRIMARY: Color32 = Color32::from_rgb(226, 232, 240); // Main borders
    pub const BORDER_SECONDARY: Color32 = Color32::from_rgb(241, 245, 249); // Subtle borders
    pub const BORDER_FOCUS: Color32 = IcnxColors::PRIMARY_500; // Focus indicators

    // Interactive States
    pub const INTERACTIVE_HOVER: Color32 = Color32::from_rgb(248, 250, 252); // Hover state
    pub const INTERACTIVE_ACTIVE: Color32 = Color32::from_rgb(241, 245, 249); // Active/pressed state
    pub const INTERACTIVE_SELECTED: Color32 = Color32::from_rgb(219, 234, 254); // Selected state

    // Status Colors (adapted for light theme)
    pub const SUCCESS: Color32 = IcnxColors::SUCCESS_600;
    pub const WARNING: Color32 = IcnxColors::WARNING_600;
    pub const ERROR: Color32 = IcnxColors::ERROR_600;
    pub const INFO: Color32 = IcnxColors::INFO_600;

    // Special Purpose
    pub const ACCENT: Color32 = IcnxColors::PRIMARY_600; // Accent color
    pub const SHADOW: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 15); // Drop shadows
}

/// Get colors for dark theme
pub fn colors_for_dark_theme() -> Box<dyn ThemeColors> {
    Box::new(DarkTheme)
}

/// Get colors for light theme  
pub fn colors_for_light_theme() -> Box<dyn ThemeColors> {
    Box::new(LightTheme)
}

/// Trait for accessing theme colors
pub trait ThemeColors {
    fn background_primary(&self) -> Color32;
    fn background_secondary(&self) -> Color32;
    fn background_tertiary(&self) -> Color32;
    fn background_elevated(&self) -> Color32;

    fn text_primary(&self) -> Color32;
    fn text_secondary(&self) -> Color32;
    fn text_tertiary(&self) -> Color32;
    fn text_disabled(&self) -> Color32;

    fn border_primary(&self) -> Color32;
    fn border_secondary(&self) -> Color32;
    fn border_focus(&self) -> Color32;

    fn interactive_hover(&self) -> Color32;
    fn interactive_active(&self) -> Color32;
    fn interactive_selected(&self) -> Color32;

    fn success(&self) -> Color32;
    fn warning(&self) -> Color32;
    fn error(&self) -> Color32;
    fn info(&self) -> Color32;

    fn accent(&self) -> Color32;
    fn shadow(&self) -> Color32;
}

impl ThemeColors for DarkTheme {
    fn background_primary(&self) -> Color32 {
        Self::BACKGROUND_PRIMARY
    }
    fn background_secondary(&self) -> Color32 {
        Self::BACKGROUND_SECONDARY
    }
    fn background_tertiary(&self) -> Color32 {
        Self::BACKGROUND_TERTIARY
    }
    fn background_elevated(&self) -> Color32 {
        Self::BACKGROUND_ELEVATED
    }

    fn text_primary(&self) -> Color32 {
        Self::TEXT_PRIMARY
    }
    fn text_secondary(&self) -> Color32 {
        Self::TEXT_SECONDARY
    }
    fn text_tertiary(&self) -> Color32 {
        Self::TEXT_TERTIARY
    }
    fn text_disabled(&self) -> Color32 {
        Self::TEXT_DISABLED
    }

    fn border_primary(&self) -> Color32 {
        Self::BORDER_PRIMARY
    }
    fn border_secondary(&self) -> Color32 {
        Self::BORDER_SECONDARY
    }
    fn border_focus(&self) -> Color32 {
        Self::BORDER_FOCUS
    }

    fn interactive_hover(&self) -> Color32 {
        Self::INTERACTIVE_HOVER
    }
    fn interactive_active(&self) -> Color32 {
        Self::INTERACTIVE_ACTIVE
    }
    fn interactive_selected(&self) -> Color32 {
        Self::INTERACTIVE_SELECTED
    }

    fn success(&self) -> Color32 {
        Self::SUCCESS
    }
    fn warning(&self) -> Color32 {
        Self::WARNING
    }
    fn error(&self) -> Color32 {
        Self::ERROR
    }
    fn info(&self) -> Color32 {
        Self::INFO
    }

    fn accent(&self) -> Color32 {
        Self::ACCENT
    }
    fn shadow(&self) -> Color32 {
        Self::SHADOW
    }
}

impl ThemeColors for LightTheme {
    fn background_primary(&self) -> Color32 {
        Self::BACKGROUND_PRIMARY
    }
    fn background_secondary(&self) -> Color32 {
        Self::BACKGROUND_SECONDARY
    }
    fn background_tertiary(&self) -> Color32 {
        Self::BACKGROUND_TERTIARY
    }
    fn background_elevated(&self) -> Color32 {
        Self::BACKGROUND_ELEVATED
    }

    fn text_primary(&self) -> Color32 {
        Self::TEXT_PRIMARY
    }
    fn text_secondary(&self) -> Color32 {
        Self::TEXT_SECONDARY
    }
    fn text_tertiary(&self) -> Color32 {
        Self::TEXT_TERTIARY
    }
    fn text_disabled(&self) -> Color32 {
        Self::TEXT_DISABLED
    }

    fn border_primary(&self) -> Color32 {
        Self::BORDER_PRIMARY
    }
    fn border_secondary(&self) -> Color32 {
        Self::BORDER_SECONDARY
    }
    fn border_focus(&self) -> Color32 {
        Self::BORDER_FOCUS
    }

    fn interactive_hover(&self) -> Color32 {
        Self::INTERACTIVE_HOVER
    }
    fn interactive_active(&self) -> Color32 {
        Self::INTERACTIVE_ACTIVE
    }
    fn interactive_selected(&self) -> Color32 {
        Self::INTERACTIVE_SELECTED
    }

    fn success(&self) -> Color32 {
        Self::SUCCESS
    }
    fn warning(&self) -> Color32 {
        Self::WARNING
    }
    fn error(&self) -> Color32 {
        Self::ERROR
    }
    fn info(&self) -> Color32 {
        Self::INFO
    }

    fn accent(&self) -> Color32 {
        Self::ACCENT
    }
    fn shadow(&self) -> Color32 {
        Self::SHADOW
    }
}
