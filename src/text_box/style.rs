use crate::{
    common::{
        color::{BORDER, PRIMARY_NORMAL, TEXT_MAIN, TEXT_MUTED},
        font_size::FONT_SIZE_MD,
        spacing::{SPACING_MD, SPACING_SM},
    },
    typewriter::TextTone,
};
use bevy::prelude::*;

const BOX_BG: Color = Color::srgb(0.1, 0.1, 0.15);

/// Colors of a text box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextBoxStyle {
    pub bg: Color,
    pub border: Color,
    pub speaker: Color,
    /// The color of [`TextTone::Normal`](TextTone::Normal).
    pub fg: Color,
    pub muted: Color,
    pub emphasis: Color,
}

impl TextBoxStyle {
    pub(super) fn tone_color(&self, tone: TextTone) -> Color {
        match tone {
            TextTone::Normal => self.fg,
            TextTone::Muted => self.muted,
            TextTone::Emphasis => self.emphasis,
        }
    }
}

impl Default for TextBoxStyle {
    fn default() -> Self {
        Self {
            bg: BOX_BG,
            border: BORDER,
            speaker: TEXT_MUTED,
            fg: TEXT_MAIN,
            muted: TEXT_MUTED,
            emphasis: PRIMARY_NORMAL,
        }
    }
}

/// The footprint of a text box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextBoxMetrics {
    pub min_height: Val,
    pub padding: UiRect,
    /// The space between the name and the passage.
    pub row_gap: Val,
    pub border_width: f32,
    pub radius: f32,
    pub font_size: FontSize,
    /// The size of the name and of muted text.
    pub small_font_size: FontSize,
}

impl TextBoxMetrics {
    pub(super) fn tone_font_size(&self, tone: TextTone) -> FontSize {
        match tone {
            TextTone::Muted => self.small_font_size,
            TextTone::Normal | TextTone::Emphasis => self.font_size,
        }
    }
}

impl Default for TextBoxMetrics {
    fn default() -> Self {
        Self {
            min_height: Val::Px(160.0),
            padding: UiRect::all(SPACING_MD),
            row_gap: SPACING_SM,
            border_width: 2.0,
            radius: 8.0,
            font_size: FONT_SIZE_MD,
            small_font_size: FontSize::Px(14.0),
        }
    }
}
