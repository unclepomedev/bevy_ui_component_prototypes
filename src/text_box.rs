//! A box for a line of dialogue: the speaker's name, and a passage that is typed out.
//!
//! The box shows what it is given and decides nothing about what comes next:
//!
//! - The app inserts a [`Speaker`] and a [`Passage`](crate::typewriter::Passage) on the box.
//! - The player asks to go on: [`TextBoxAdvance`]. A click on a [`text_box_click_area`] does
//!   this; for a key, the app triggers it.
//! - While the passage is being typed, this shows all of it. Once it is all shown, the box
//!   triggers [`TextBoxNext`], and the app inserts the next passage or closes the box.
//!
//! One text box at a time is assumed: a click advances every text box there is.

mod builder;
mod components;
mod interact;
mod style;
mod sync;

pub use self::{
    builder::{TextBoxBuilder, text_box},
    components::{Speaker, TextBox, TextBoxClickArea, text_box_click_area},
    interact::{TextBoxAdvance, TextBoxNext},
    style::{TextBoxMetrics, TextBoxStyle},
};

use self::{
    interact::{advance, advance_on_click},
    sync::{rebuild_spans, sync_body_font, sync_frame, sync_name, sync_spans},
};
use bevy::{prelude::*, ui::UiSystems};

pub(crate) struct TextBoxPlugin;
impl Plugin for TextBoxPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(advance)
            .add_observer(advance_on_click)
            .add_systems(
                PostUpdate,
                (
                    rebuild_spans,
                    sync_spans,
                    sync_name,
                    sync_body_font,
                    sync_frame,
                )
                    .chain()
                    .before(UiSystems::Prepare),
            );
    }
}

#[cfg(test)]
mod tests;
