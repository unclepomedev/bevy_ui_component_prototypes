use super::components::CellKind;
use crate::{
    button::{ButtonShape, ButtonStyle, ButtonStyles},
    common::{
        StateColors,
        color::{BG_HOVERED, BG_NORMAL, BG_PRESSED, BORDER, DISABLED},
    },
};
use bevy::prelude::*;

/// In pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridFrameShape {
    pub border_width: f32,
    pub radius: f32,
}

impl Default for GridFrameShape {
    fn default() -> Self {
        Self {
            border_width: 2.0,
            radius: 8.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridFrameStyle {
    pub bg: Color,
    pub border: Color,
    pub shape: GridFrameShape,
}

#[derive(Clone, Debug)]
pub struct GridCellStyle {
    /// The cell is drawn like a button, so a sliced `surface` or a glow works as it does there, except that the grid
    /// cuts a glow off at its edge. `fg` is the color of the count.
    pub frame: ButtonStyle,
    /// The color the image of the item is multiplied with.
    pub image: StateColors,
}

#[derive(Clone, Debug)]
pub struct ItemGridStyle {
    pub frame: GridFrameStyle,
    pub item: GridCellStyle,
    pub empty: GridCellStyle,
}

impl ItemGridStyle {
    pub(crate) fn cell(&self, kind: CellKind) -> &GridCellStyle {
        match kind {
            CellKind::Empty => &self.empty,
            CellKind::Item => &self.item,
        }
    }
}

impl Default for ItemGridStyle {
    fn default() -> Self {
        let image = StateColors {
            disabled: Color::srgba(1.0, 1.0, 1.0, 0.35),
            ..StateColors::uniform(Color::WHITE)
        };
        let cell = |bg| GridCellStyle {
            frame: ButtonStyle {
                bg,
                shape: ButtonShape {
                    border_width: 1.0,
                    radius: 4.0,
                },
                ..ButtonStyles::default().base
            },
            image,
        };
        Self {
            frame: GridFrameStyle {
                bg: BG_NORMAL,
                border: BORDER,
                shape: GridFrameShape::default(),
            },
            item: cell(StateColors {
                normal: BG_PRESSED,
                hovered: BG_HOVERED,
                pressed: BG_PRESSED,
                disabled: DISABLED,
                focused: BG_HOVERED,
            }),
            // Nothing to pick up there, so the pointer changes nothing.
            empty: cell(StateColors::uniform(BG_PRESSED)),
        }
    }
}

/// In logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemGridMetrics {
    /// With the border of the cell.
    pub cell_size: Vec2,
    pub gap: f32,
    /// Between the frame and the cells. The scroll indicators and the focus ring are drawn in it, so it should be at
    /// least as wide as they are.
    pub padding: f32,
    /// Between the border of a cell and the item.
    pub cell_padding: f32,
    pub count_font_size: FontSize,
}

impl Default for ItemGridMetrics {
    fn default() -> Self {
        Self {
            cell_size: Vec2::splat(64.0),
            gap: 4.0,
            padding: 12.0,
            cell_padding: 4.0,
            count_font_size: FontSize::Px(16.0),
        }
    }
}
