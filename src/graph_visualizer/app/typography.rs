//! Sistema tipografico normalizado do aplicativo em 3 familias:
//!
//! 1. **Display** (`display`): titulos, faixas de cabecalho, secoes e rotulos de vertices.
//! 2. **Body** (`Proportional`): interface geral, descricoes, botoes, tooltips e legendas.
//! 3. **Mono** (`Monospace`): valores numericos, pesos, metricas, matrizes, fronteira e contadores.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, RichText, TextStyle,
};

/// Nome da familia tipografica de destaque (`Display`).
pub const DISPLAY_FAMILY_NAME: &str = "display";

/// Candidatos de fonte display/bold no sistema (com fallback automatico para a fonte embutida).
const SYSTEM_DISPLAY_FONT_PATHS: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    "/usr/share/fonts/truetype/ubuntu/Ubuntu-B.ttf",
    "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
];

#[must_use]
pub fn display_family() -> FontFamily {
    FontFamily::Name(DISPLAY_FAMILY_NAME.into())
}

#[must_use]
pub const fn body_family() -> FontFamily {
    FontFamily::Proportional
}

#[must_use]
pub const fn mono_family() -> FontFamily {
    FontFamily::Monospace
}

/// Registra as 3 familias tipograficas e normaliza a escala de [`TextStyle`] no contexto `egui`.
pub fn configure_typography(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let mut display_chain = Vec::new();
    for path in SYSTEM_DISPLAY_FONT_PATHS {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                String::from("system_display_bold"),
                Arc::new(FontData::from_owned(bytes)),
            );
            display_chain.push(String::from("system_display_bold"));
            break;
        }
    }

    if let Some(proportional_chain) = fonts.families.get(&FontFamily::Proportional) {
        display_chain.extend(proportional_chain.iter().cloned());
    }
    fonts.families.insert(display_family(), display_chain);
    ctx.set_fonts(fonts);

    ctx.style_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, FontId::new(16.0, display_family())),
            (TextStyle::Body, FontId::new(13.0, body_family())),
            (TextStyle::Button, FontId::new(13.0, body_family())),
            (TextStyle::Small, FontId::new(11.5, body_family())),
            (TextStyle::Monospace, FontId::new(12.0, mono_family())),
        ]
        .into();
    });
}

#[must_use]
pub fn section_header_text(text: impl Into<String>) -> RichText {
    RichText::new(text)
        .font(FontId::new(14.5, display_family()))
        .color(Color32::from_rgb(241, 245, 249))
}

#[must_use]
pub fn subheader_text(text: impl Into<String>) -> RichText {
    RichText::new(text)
        .font(FontId::new(13.0, display_family()))
        .color(Color32::from_rgb(226, 232, 240))
}

#[must_use]
pub fn mono_text(text: impl Into<String>) -> RichText {
    RichText::new(text).font(FontId::new(12.0, mono_family()))
}

#[must_use]
pub fn mono_small(text: impl Into<String>) -> RichText {
    RichText::new(text).font(FontId::new(11.0, mono_family()))
}

#[must_use]
pub fn canvas_node_font(zoom: f32) -> FontId {
    FontId::new((13.0 * zoom.sqrt()).clamp(9.0, 20.0), display_family())
}

#[must_use]
pub fn canvas_weight_font(zoom: f32) -> FontId {
    FontId::new((11.5 * zoom.sqrt()).clamp(9.0, 16.0), mono_family())
}

#[must_use]
pub fn canvas_badge_font() -> FontId {
    FontId::new(10.5, mono_family())
}

#[must_use]
pub fn canvas_legend_font() -> FontId {
    FontId::new(11.0, body_family())
}
