use bevy::{
    ecs::system::SystemParam,
    input_focus::{InputFocus, InputFocusVisible},
    prelude::*,
    ui::{InteractionDisabled, UiSystems},
};

/// When the focus indicator is drawn on the focused widget.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FocusIndicator {
    /// Follows Bevy's [`InputFocusVisible`]: a pointer click hides it, the keyboard shows it again.
    #[default]
    Auto,
    /// Always drawn on the focused widget, whatever `InputFocusVisible` says.
    Always,
}

impl FocusIndicator {
    pub(crate) fn is_visible(self, visible: Option<&InputFocusVisible>) -> bool {
        self == FocusIndicator::Always || visible.is_some_and(|visible| visible.0)
    }
}

/// An entity that can get [`ShowsFocus`]. [`KeyboardNavigable`](super::tab_order::KeyboardNavigable) brings it along;
/// a part that manages its own `TabIndex` takes it alone, as that one would overwrite the index.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(crate) struct FocusTarget;

/// Present on the widget of this crate that holds the visible focus indicator.
///
/// - The state behind the focus ring, for a look the ring cannot give.
/// - Set while the entity has the input focus, the indicator is visible, and the widget is not disabled.
/// - The crate adds and removes it; do not insert it yourself.
/// - Updated in `PostUpdate`, together with the ring.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct ShowsFocus;

pub(crate) struct ShowsFocusPlugin;
impl Plugin for ShowsFocusPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FocusIndicator>()
            .add_systems(PostUpdate, mark_visible_focus.before(UiSystems::Prepare));
    }
}

/// Follows which widget should show its focus ring.
#[derive(SystemParam)]
pub(crate) struct FocusRingTracker<'w, 's> {
    // Optional so that apps without `InputFocusPlugin` simply have no focused widget.
    focus: Option<Res<'w, InputFocus>>,
    visible: Option<Res<'w, InputFocusVisible>>,
    indicator: Res<'w, FocusIndicator>,
    last: Local<'s, Option<Entity>>,
}

impl FocusRingTracker<'_, '_> {
    /// Returns the entity whose focus indicator is visible right now, and the entities
    /// whose ring state has changed since the previous call (the old and the new owner).
    pub(crate) fn update(&mut self) -> (Option<Entity>, Vec<Entity>) {
        let focused = self
            .focus
            .as_deref()
            .and_then(InputFocus::get)
            .filter(|_| self.indicator.is_visible(self.visible.as_deref()));
        let previous = std::mem::replace(&mut *self.last, focused);
        let moved = if previous == focused {
            Vec::new()
        } else {
            previous.into_iter().chain(focused).collect()
        };
        (focused, moved)
    }
}

/// Returns an `Outline` without color or size.
pub(crate) fn hidden_outline() -> Outline {
    Outline::new(Val::Px(0.0), Val::Px(0.0), Color::NONE)
}

fn mark_visible_focus(
    focus: Option<Res<InputFocus>>,
    visible: Option<Res<InputFocusVisible>>,
    indicator: Res<FocusIndicator>,
    widgets: Query<Has<InteractionDisabled>, With<FocusTarget>>,
    mut last: Local<Option<Entity>>,
    mut commands: Commands,
) {
    let marked = focus
        .as_deref()
        .and_then(InputFocus::get)
        .filter(|_| indicator.is_visible(visible.as_deref()))
        .filter(|entity| widgets.get(*entity) == Ok(false));
    if marked == *last {
        return;
    }
    if let Some(previous) = *last {
        commands.entity(previous).try_remove::<ShowsFocus>();
    }
    if let Some(entity) = marked {
        commands.entity(entity).try_insert(ShowsFocus);
    }
    *last = marked;
}

/// Outline drawn around a button while its focus indicator is visible.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusRing {
    pub color: Color,
    pub width: Val,
    pub offset: Val,
}

impl FocusRing {
    /// No ring; focus is conveyed by the `focused` colors alone.
    pub const NONE: Self = Self {
        color: Color::NONE,
        width: Val::Px(0.0),
        offset: Val::Px(0.0),
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::tab_order::{KeyboardNavigable, TabOrderPlugin};
    use bevy::input_focus::tab_navigation::TabIndex;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TabOrderPlugin, ShowsFocusPlugin))
            .insert_resource(InputFocusVisible(true));
        app
    }

    fn focus(app: &mut App, entity: Entity) {
        app.insert_resource(InputFocus::from_entity(entity));
        app.update();
    }

    /// A part that manages its own tab stop is marked like a widget, and its `TabIndex` is left to it.
    #[test]
    fn a_focus_target_is_marked_but_keeps_its_tab_index() {
        let mut app = app();
        let part = app.world_mut().spawn((FocusTarget, TabIndex(0))).id();
        focus(&mut app, part);
        assert!(app.world().get::<ShowsFocus>(part).is_some());

        app.world_mut().entity_mut(part).insert(InteractionDisabled);
        app.update();
        assert!(app.world().get::<ShowsFocus>(part).is_none());
        assert_eq!(app.world().get::<TabIndex>(part).unwrap().0, 0);
    }

    #[test]
    fn a_keyboard_navigable_widget_is_a_focus_target() {
        let mut app = app();
        let widget = app.world_mut().spawn(KeyboardNavigable).id();
        focus(&mut app, widget);
        assert!(app.world().get::<ShowsFocus>(widget).is_some());
    }

    #[test]
    fn an_entity_of_the_app_is_not_marked() {
        let mut app = app();
        let other = app.world_mut().spawn(TabIndex(0)).id();
        focus(&mut app, other);
        assert!(app.world().get::<ShowsFocus>(other).is_none());
    }
}
