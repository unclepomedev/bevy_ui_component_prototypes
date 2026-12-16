use super::Scenario;
use crate::text_box::TextBoxNext;
use bevy::prelude::*;

/// Plays a [`Scenario`] on the text box it is on, from the first page once the scenario is loaded.
/// Insert another one to start over. If the file cannot be loaded, the box stays as it is.
#[derive(Component, Clone, Debug)]
pub struct ScenarioPlayer {
    scenario: Handle<Scenario>,
    progress: Progress,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Progress {
    Loading,
    Page(usize),
    Ended,
}

impl ScenarioPlayer {
    pub fn new(scenario: Handle<Scenario>) -> Self {
        Self {
            scenario,
            progress: Progress::Loading,
        }
    }

    /// The index of the page being shown; `None` while loading and once the scenario is over.
    pub fn page_index(&self) -> Option<usize> {
        match self.progress {
            Progress::Page(index) => Some(index),
            _ => None,
        }
    }
}

/// The last page of the scenario on `entity` has been read.
#[derive(EntityEvent, Clone, Copy, Debug)]
pub struct ScenarioEnded {
    pub entity: Entity,
}

/// Shows the page at `index` on the box, or tells the end if there is none.
fn go_to(
    index: usize,
    entity: Entity,
    player: &mut ScenarioPlayer,
    scenario: &Scenario,
    commands: &mut Commands,
) {
    match scenario.pages.get(index) {
        Some(page) => {
            player.progress = Progress::Page(index);
            commands
                .entity(entity)
                .insert((page.speaker.clone(), page.passage.clone()));
        }
        None => {
            player.progress = Progress::Ended;
            commands.trigger(ScenarioEnded { entity });
        }
    }
}

pub(super) fn start_loaded(
    mut players: Query<(Entity, &mut ScenarioPlayer)>,
    scenarios: Res<Assets<Scenario>>,
    mut commands: Commands,
) {
    for (entity, mut player) in &mut players {
        if player.progress != Progress::Loading {
            continue;
        }
        if let Some(scenario) = scenarios.get(&player.scenario) {
            go_to(0, entity, &mut player, scenario, &mut commands);
        }
    }
}

pub(super) fn show_next(
    next: On<TextBoxNext>,
    mut players: Query<&mut ScenarioPlayer>,
    scenarios: Res<Assets<Scenario>>,
    mut commands: Commands,
) {
    let Ok(mut player) = players.get_mut(next.entity) else {
        return;
    };
    // The end is told once.
    let Progress::Page(index) = player.progress else {
        return;
    };
    if let Some(scenario) = scenarios.get(&player.scenario) {
        go_to(index + 1, next.entity, &mut player, scenario, &mut commands);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        scenario::{Page, ScenarioPlugin},
        text_box::Speaker,
        typewriter::Passage,
    };
    use std::{thread::sleep, time::Duration};

    #[derive(Resource, Default)]
    struct Ended(u32);

    fn page(speaker: &str, text: &str) -> Page {
        Page {
            speaker: Speaker::named(speaker),
            passage: Passage::new().text(text),
        }
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), ScenarioPlugin))
            .init_resource::<Ended>()
            .add_observer(|_: On<ScenarioEnded>, mut ended: ResMut<Ended>| ended.0 += 1);
        app
    }

    fn shown(app: &App, entity: Entity) -> (Speaker, String) {
        let entity = app.world().entity(entity);
        (
            entity.get::<Speaker>().unwrap().clone(),
            entity.get::<Passage>().unwrap().plain_text(),
        )
    }

    #[test]
    fn pages_are_shown_in_order_and_the_end_is_told_once() {
        let mut app = app();
        let scenario = Scenario {
            pages: vec![page("A", "one"), page("B", "two")],
        };
        let handle = app
            .world_mut()
            .resource_mut::<Assets<Scenario>>()
            .add(scenario);
        let entity = app.world_mut().spawn(ScenarioPlayer::new(handle)).id();

        app.update();
        assert_eq!(shown(&app, entity), (Speaker::named("A"), "one".into()));

        for _ in 0..3 {
            app.world_mut().trigger(TextBoxNext { entity });
            app.world_mut().flush();
        }
        assert_eq!(shown(&app, entity), (Speaker::named("B"), "two".into()));
        assert_eq!(app.world().resource::<Ended>().0, 1);
        assert_eq!(
            app.world()
                .get::<ScenarioPlayer>(entity)
                .unwrap()
                .page_index(),
            None
        );
    }

    #[test]
    fn inserting_a_player_again_starts_over() {
        let mut app = app();
        let scenario = Scenario {
            pages: vec![page("A", "one")],
        };
        let handle = app
            .world_mut()
            .resource_mut::<Assets<Scenario>>()
            .add(scenario);
        let entity = app
            .world_mut()
            .spawn(ScenarioPlayer::new(handle.clone()))
            .id();
        app.update();
        app.world_mut().trigger(TextBoxNext { entity });
        app.world_mut().flush();
        assert_eq!(app.world().resource::<Ended>().0, 1);

        app.world_mut()
            .entity_mut(entity)
            .insert(ScenarioPlayer::new(handle));
        app.update();
        assert_eq!(
            app.world()
                .get::<ScenarioPlayer>(entity)
                .unwrap()
                .page_index(),
            Some(0)
        );
    }

    #[test]
    fn a_file_is_played_once_it_is_loaded() {
        let mut app = app();
        let handle = app
            .world()
            .resource::<AssetServer>()
            .load("scenarios/demo.scenario.ron");
        let entity = app.world_mut().spawn(ScenarioPlayer::new(handle)).id();

        for _ in 0..1000 {
            app.update();
            if app.world().entity(entity).get::<Speaker>().is_some() {
                break;
            }
            sleep(Duration::from_millis(5));
        }

        let (speaker, text) = shown(&app, entity);
        assert_eq!(speaker, Speaker::named("案内人"));
        assert!(text.starts_with("ようこそ。"));
    }
}
