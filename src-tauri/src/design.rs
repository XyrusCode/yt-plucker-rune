//! Cobalt & Obsidian design tokens for the Rune UI.
//!
//! The palette, type ramp, spacing and radii come from the Stitch design system
//! committed in `docs/stitch-design-spec.md`. Views should read colours from a
//! [`Palette`] and never hard-code a hex value.

use rune::{Color, El, col, el, text};

fn c(hex: &str) -> Color {
    rune::color::hex(hex).expect("design token is a valid hex colour")
}

/// One appearance of the design system.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub surface_dim: Color,
    pub surface_container: Color,
    pub surface_high: Color,
    pub border: Color,
    pub outline: Color,
    pub border_subtle: Color,
    pub text: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub primary: Color,
    pub primary_hover: Color,
    pub on_primary: Color,
    pub primary_container: Color,
    pub on_primary_container: Color,
    pub secondary: Color,
    pub secondary_container: Color,
    pub on_secondary_container: Color,
    pub tertiary: Color,
    pub tertiary_container: Color,
    pub on_tertiary_container: Color,
    pub error: Color,
    pub error_container: Color,
    pub success: Color,
    pub success_container: Color,
    pub hover: Color,
    pub press: Color,
    pub shadow: Color,
    pub scrim: Color,
}

/// The dark "Obsidian" appearance, exactly as specified by Stitch.
pub fn dark() -> Palette {
    Palette {
        bg: c("#0B0D14"),
        surface: c("#171B2B"),
        surface_dim: c("#111420"),
        surface_container: c("#20263B"),
        surface_high: c("#2A324D"),
        border: c("#262D45"),
        outline: c("#343D5C"),
        border_subtle: c("#1D2236"),
        text: c("#F8FAFC"),
        text_secondary: c("#A3B1CC"),
        text_muted: c("#6B7A99"),
        primary: c("#4F7DFF"),
        primary_hover: c("#6891FF"),
        on_primary: c("#FFFFFF"),
        primary_container: c("#1A2B5C"),
        on_primary_container: c("#DBEAFE"),
        secondary: c("#14B8A6"),
        secondary_container: c("#113836"),
        on_secondary_container: c("#5EEAD4"),
        tertiary: c("#F59E0B"),
        tertiary_container: c("#3D2B10"),
        on_tertiary_container: c("#FCD34D"),
        error: c("#F43F5E"),
        error_container: c("#3B1520"),
        success: c("#22C55E"),
        success_container: c("#123622"),
        hover: c("#0DFFFFFF"),
        press: c("#14FFFFFF"),
        shadow: c("#80000000"),
        scrim: c("#99000000"),
    }
}

/// The light appearance; Stitch mocks dark only, these keep the same hues with
/// contrast-safe foregrounds (see the design spec).
pub fn light() -> Palette {
    Palette {
        bg: c("#F4F6FB"),
        surface: c("#FFFFFF"),
        surface_dim: c("#EDF0F7"),
        surface_container: c("#F1F4FA"),
        surface_high: c("#E4E9F4"),
        border: c("#DDE3EF"),
        outline: c("#CBD3E4"),
        border_subtle: c("#E9EDF5"),
        text: c("#0F1420"),
        text_secondary: c("#4A5568"),
        text_muted: c("#6B7A99"),
        primary: c("#2F5FE0"),
        primary_hover: c("#2450C8"),
        on_primary: c("#FFFFFF"),
        primary_container: c("#E1E9FF"),
        on_primary_container: c("#12265C"),
        secondary: c("#0F766E"),
        secondary_container: c("#D5F5F0"),
        on_secondary_container: c("#0B4F4A"),
        tertiary: c("#B45309"),
        tertiary_container: c("#FEF0D6"),
        on_tertiary_container: c("#6B3D08"),
        error: c("#C0284A"),
        error_container: c("#FDE4E9"),
        success: c("#15803D"),
        success_container: c("#DCFCE7"),
        hover: c("#0A000000"),
        press: c("#12000000"),
        shadow: c("#2E000000"),
        scrim: c("#66000000"),
    }
}

/// Palette for an appearance.
pub fn palette(dark_mode: bool) -> Palette {
    if dark_mode { dark() } else { light() }
}

/// 8 pt spacing scale.
pub mod space {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 16.0;
    pub const LG: f32 = 24.0;
    pub const XL: f32 = 32.0;
    pub const RAIL: f32 = 240.0;
    pub const HEADER: f32 = 64.0;
    pub const TITLEBAR: f32 = 40.0;
    pub const STATUS: f32 = 28.0;
}

/// Stitch radii: cards 18, inputs 14, buttons 10, chips 8.
pub mod radius {
    pub const SM: f32 = 4.0;
    pub const BASE: f32 = 6.0;
    pub const MD: f32 = 8.0;
    pub const LG: f32 = 10.0;
    pub const XL: f32 = 14.0;
    pub const CARD: f32 = 18.0;
    pub const FULL: f32 = 999.0;
}

/// Hanken Grotesk type ramp, in points.
pub mod type_ {
    use rune::tok::TextStyle;

    pub const BRAND: TextStyle = TextStyle::new(18.0, 600.0);
    pub const PAGE: TextStyle = TextStyle::new(20.0, 600.0);
    pub const TITLE: TextStyle = TextStyle::new(15.0, 600.0);
    pub const BODY: TextStyle = TextStyle::new(13.0, 400.0);
    pub const LABEL: TextStyle = TextStyle::new(12.0, 500.0);
    pub const META: TextStyle = TextStyle::new(11.0, 400.0);
    pub const SECTION: TextStyle = TextStyle::new(11.0, 600.0);
    pub const METRIC: TextStyle = TextStyle::new(24.0, 600.0).features("'tnum' 1");
    pub const NUMERIC: TextStyle = TextStyle::new(12.0, 500.0).features("'tnum' 1");
    pub const BUTTON: TextStyle = TextStyle::new(13.0, 500.0);
    pub const GLYPH: TextStyle = TextStyle::new(16.0, 600.0);
}

/// Semantic tone for pills and tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Primary,
    Secondary,
    Tertiary,
    Success,
    Danger,
    Neutral,
}

/// Foreground, container and border for a tone.
pub fn tone_colors(p: &Palette, tone: Tone) -> (Color, Color, Color) {
    match tone {
        Tone::Primary => (p.on_primary_container, p.primary_container, p.primary.alpha(0.4)),
        Tone::Secondary => (p.on_secondary_container, p.secondary_container, p.secondary.alpha(0.4)),
        Tone::Tertiary => (p.on_tertiary_container, p.tertiary_container, p.tertiary.alpha(0.4)),
        Tone::Success => (p.success, p.success_container, p.success.alpha(0.4)),
        Tone::Danger => (p.error, p.error_container, p.error.alpha(0.4)),
        Tone::Neutral => (p.text_secondary, p.surface_container, p.border),
    }
}

/// A bordered surface card.
pub fn card(p: &Palette) -> El {
    col().fill(p.surface).radius(radius::CARD).border(1.0, p.border)
}

/// A small pill label.
pub fn pill(p: &Palette, label: &str, tone: Tone) -> El {
    let (fg, bg, border) = tone_colors(p, tone);
    el()
        .radius(radius::FULL)
        .px(space::SM)
        .py(2.0)
        .fill(bg)
        .border(1.0, border)
        .child(text(label.to_string()).font(type_::LABEL).color(fg))
}

/// A rounded media tile with a text glyph, standing in for Stitch's icon tiles.
pub fn tile(p: &Palette, glyph: &str, tone: Tone, size: f32) -> El {
    let (fg, bg, border) = tone_colors(p, tone);
    el()
        .size(size, size)
        .center()
        .radius(radius::XL)
        .fill(bg)
        .border(1.0, border)
        .child(text(glyph.to_string()).font(type_::GLYPH).color(fg))
}

/// Section eyebrow.
pub fn section_label(p: &Palette, label: &str) -> El {
    text(label.to_uppercase()).font(type_::SECTION).color(p.text_muted)
}

/// Thin progress track with a cobalt fill.
pub fn progress(p: &Palette, fraction: f32, height: f32) -> El {
    let f = fraction.clamp(0.0, 1.0);
    el()
        .h(height)
        .w_full()
        .radius(radius::FULL)
        .fill(p.surface_container)
        .child(
            el()
                .h(height)
                .w_frac(if f > 0.0 { f } else { 0.001 })
                .radius(radius::FULL)
                .fill(p.primary),
        )
}

/// Brand lockup: cobalt tile, wordmark and version chip.
pub fn brand(p: &Palette, version: &str) -> El {
    rune::row()
        .items_center()
        .gap(space::SM)
        .child(tile(p, "↓", Tone::Primary, 32.0))
        .child(text("Video Plucker".to_string()).font(type_::BRAND).color(p.text))
        .child(
            el()
                .radius(radius::MD)
                .px(space::SM)
                .py(1.0)
                .fill(p.surface_container)
                .border(1.0, p.outline)
                .child(text(format!("v{version}")).font(type_::META).color(p.text_secondary)),
        )
}

/// A coloured status dot.
pub fn dot(color: Color, size: f32) -> El {
    el().size(size, size).radius(size / 2.0).fill(color)
}
