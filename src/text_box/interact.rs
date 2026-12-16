use super::components::{TextBox, TextBoxClickArea};
use crate::playback::PlaybackClock;
use bevy::{picking::events::PointerClick, prelude::*};

/// Asks a text box to go on: to show all of its passage, or if it has, to ask for the next.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct TextBoxAdvance {
    pub entity: Entity,
}

/// The player has read the passage of this box and asks for the next one.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct TextBoxNext {
    pub entity: Entity,
}

pub(super) fn advance(
    request: On<TextBoxAdvance>,
    mut boxes: Query<&mut PlaybackClock, With<TextBox>>,
    mut commands: Commands,
) {
    let Ok(mut clock) = boxes.get_mut(request.entity) else {
        return;
    };
    if clock.is_finished() {
        commands.trigger(TextBoxNext {
            entity: request.entity,
        });
    } else if clock.is_playing() {
        let end = clock.duration();
        clock.seek(end);
    }
}

pub(super) fn advance_on_click(
    click: On<PointerClick>,
    areas: Query<(), With<TextBoxClickArea>>,
    boxes: Query<Entity, With<TextBox>>,
    mut commands: Commands,
) {
    if click.button != PointerButton::Primary || !areas.contains(click.entity) {
        return;
    }
    for entity in &boxes {
        commands.trigger(TextBoxAdvance { entity });
    }
}
