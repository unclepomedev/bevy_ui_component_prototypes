//! Conversations played on the [`text_box`](crate::text_box).
//!
//! A [`Scenario`] is an asset read from a `*.scenario.ron` file (see `assets/scenarios/demo.scenario.ron`).
//! Add [`ScenarioPlugin`] next to `UiComponentPrototypesPlugin`, and put a [`ScenarioPlayer`] on a text box.
//! A scenario made in code is added to `Assets<Scenario>` and played the same way.
//! Needs Bevy's `AssetPlugin`, which is in `DefaultPlugins`.

mod data;
mod loader;
mod player;

pub use self::{
    data::{Page, Scenario},
    player::{ScenarioEnded, ScenarioPlayer},
};

use bevy::prelude::*;

/// Loads scenario files and plays them on text boxes. Not part of `UiComponentPrototypesPlugin`,
/// which does not need assets.
pub struct ScenarioPlugin;
impl Plugin for ScenarioPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<Scenario>()
            .init_asset_loader::<loader::ScenarioLoader>()
            .add_systems(Update, player::start_loaded)
            .add_observer(player::show_next);
    }
}
