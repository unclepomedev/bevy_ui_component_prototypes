use bevy::prelude::*;
use std::sync::Arc;

/// Inserts a bundle of the app whose type is erased. For parts that are spawned more than once, which a `FnOnce`
/// cannot serve.
pub(crate) type BundleSpawner = Arc<dyn Fn(&mut EntityWorldMut) + Send + Sync>;

pub(crate) fn spawner(bundle: impl Bundle + Clone) -> BundleSpawner {
    Arc::new(move |entity: &mut EntityWorldMut| {
        entity.insert(bundle.clone());
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component, Clone, Debug, PartialEq)]
    struct Tag(&'static str);

    #[test]
    fn one_spawner_serves_several_entities() {
        let mut world = World::new();
        let spawn = spawner(Tag("a"));
        for _ in 0..2 {
            let mut entity = world.spawn_empty();
            spawn(&mut entity);
            assert_eq!(entity.get::<Tag>(), Some(&Tag("a")));
        }
    }
}
