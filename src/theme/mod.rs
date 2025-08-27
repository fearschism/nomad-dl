use egui::Context;

/// The complete theming system for ICNX
pub mod colors;
pub mod design_tokens;
pub mod icons;
pub mod spacing;

pub use design_tokens::DesignTokens;
pub use icons::*;

/// Apply ICNX theme to the egui context
pub fn apply_theme(ctx: &egui::Context) {
    // For now, we'll just set the dark theme by default
    // TODO: Add proper theme switching support when egui supports it better
    let tokens = DesignTokens::dark_theme();
    let mut style = (*ctx.style()).clone();

    tokens.apply_to_style(&mut style);
    ctx.set_style(std::sync::Arc::new(style));
}

/// Get design tokens for dark theme (primary theme)
pub fn get_design_tokens() -> &'static DesignTokens {
    &DARK_TOKENS
}

/// Extension trait for egui Context to access ICNX design tokens
pub trait ContextExt {
    fn icnx_tokens(&self) -> &'static DesignTokens;
}

impl ContextExt for egui::Context {
    fn icnx_tokens(&self) -> &'static DesignTokens {
        &DARK_TOKENS
    }
}

// Singleton instances of design tokens
static DARK_TOKENS: std::sync::LazyLock<DesignTokens> =
    std::sync::LazyLock::new(|| DesignTokens::dark_theme());
