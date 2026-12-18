use super::style::ButtonGlow;
use bevy::{color::Alpha, ecs::system::SystemParam, prelude::*};

/// Marks a `BoxShadow` written by the crate, so that only that one is removed.
#[derive(Component)]
pub(crate) struct ManagedGlow;

/// Draws or removes the glow of a button.
#[derive(SystemParam)]
pub(crate) struct ButtonGlowPaint<'w, 's> {
    commands: Commands<'w, 's>,
    shadows: Query<'w, 's, (Option<&'static mut BoxShadow>, Has<ManagedGlow>)>,
}

impl ButtonGlowPaint<'_, '_> {
    /// Sets the shadow for `color`, or removes the crate's own when there is no glow. The app's own `BoxShadow` is left alone.
    pub(crate) fn apply(&mut self, button: Entity, glow: Option<&ButtonGlow>, color: Color) {
        let Ok((shadow, managed)) = self.shadows.get_mut(button) else {
            return;
        };
        let want = glow
            .filter(|_| color.alpha() > 0.0)
            .map(|glow| BoxShadow::new(color, Val::ZERO, Val::ZERO, glow.spread, glow.blur));
        match (want, shadow) {
            (Some(want), Some(mut shadow)) => {
                if *shadow != want {
                    *shadow = want;
                }
                if !managed {
                    self.commands.entity(button).try_insert(ManagedGlow);
                }
            }
            (Some(want), None) => {
                self.commands.entity(button).try_insert((want, ManagedGlow));
            }
            (None, _) if managed => {
                self.commands
                    .entity(button)
                    .try_remove::<(BoxShadow, ManagedGlow)>();
            }
            (None, _) => {}
        }
    }
}
