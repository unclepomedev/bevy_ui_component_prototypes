use super::{choose::GridRequests, components::GridContents, selection::update_chosen_cells};
use crate::{
    common::{
        ValueKey,
        spawner::{BundleSpawner, spawner},
    },
    tooltip::Tooltip,
};
use bevy::{
    ecs::{lifecycle::HookContext, world::DeferredWorld},
    prelude::*,
};

/// What one cell of an [`ItemGrid`](super::ItemGrid) holds.
#[derive(Clone)]
pub struct GridItem<V: ValueKey> {
    key: Option<V>,
    content: CellContent,
}

#[derive(Clone, Default)]
pub(crate) struct CellContent {
    pub(crate) body: CellBody,
    pub(crate) count: Option<u32>,
    pub(crate) overlays: Vec<BundleSpawner>,
    pub(crate) disabled: bool,
    pub(crate) tooltip: Option<Tooltip>,
}

#[derive(Clone, Default)]
pub(crate) enum CellBody {
    #[default]
    Empty,
    Image(ImageNode),
    Bundle(BundleSpawner),
}

impl<V: ValueKey> GridItem<V> {
    /// An item shown as an image. Give an `ImageNode` instead of a handle for a texture atlas, a flip or a color.
    pub fn new(key: V, image: impl Into<ImageNode>) -> Self {
        Self::with_body(Some(key), CellBody::Image(image.into()))
    }

    /// An item shown as `bundle`, which is spawned again every time the items change.
    /// A text marked [`ButtonLabel`](crate::button::ButtonLabel) gets the color and the font of the theme.
    pub fn content(key: V, bundle: impl Bundle + Clone) -> Self {
        Self::with_body(Some(key), CellBody::Bundle(spawner(bundle)))
    }

    /// Leaves a cell empty between items. The cells after the last item are empty anyway.
    pub fn empty() -> Self {
        Self::with_body(None, CellBody::Empty)
    }

    fn with_body(key: Option<V>, body: CellBody) -> Self {
        Self {
            key,
            content: CellContent { body, ..default() },
        }
    }

    /// Shown in the bottom right corner.
    pub fn count(mut self, count: u32) -> Self {
        self.content.count = Some(count);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.content.disabled = disabled;
        self
    }

    /// A disabled item shows it too: that is the place to say why.
    pub fn tooltip(mut self, tooltip: Tooltip) -> Self {
        self.content.tooltip = Some(tooltip);
        self
    }

    /// Draws `bundle` over the item. Its parent covers the inside of the cell: place it there with a `Node`.
    /// Can be called more than once; a later one is in front.
    pub fn overlay(mut self, bundle: impl Bundle + Clone) -> Self {
        self.content.overlays.push(spawner(bundle));
        self
    }

    /// `None` for an empty cell.
    pub fn key(&self) -> Option<&V> {
        self.key.as_ref()
    }
}

/// The items of an [`ItemGrid`](super::ItemGrid). Insert it on the grid to change them, with the same `V` the grid was
/// built with.
///
/// The keys must differ from each other. For two stacks of the same item, use what tells the stacks apart.
#[derive(Component)]
#[require(GridRequests = GridRequests::of::<V>())]
#[component(immutable, on_insert = show_items::<V>)]
pub struct GridItems<V: ValueKey>(pub Vec<GridItem<V>>);

fn show_items<V: ValueKey>(mut world: DeferredWorld, context: HookContext) {
    let Some(GridItems(items)) = world.get::<GridItems<V>>(context.entity) else {
        return;
    };
    if has_duplicate(items.iter().filter_map(GridItem::key)) {
        warn_once!("GridItems has the same key more than once: the keys of a grid must differ");
    }
    let items = items.iter().map(|item| item.content.clone()).collect();
    world
        .commands()
        .entity(context.entity)
        .try_insert(GridContents { items });
    update_chosen_cells::<V>(&mut world, context.entity);
}

fn has_duplicate<'a, V: ValueKey>(keys: impl Iterator<Item = &'a V> + Clone) -> bool {
    let mut rest = keys;
    while let Some(key) = rest.next() {
        if rest.clone().any(|other| other == key) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_given_twice_is_found_wherever_it_is() {
        assert!(!has_duplicate([1, 2, 3].iter()));
        assert!(has_duplicate([1, 2, 1].iter()));
        assert!(has_duplicate([1, 2, 2].iter()));
        assert!(!has_duplicate(<[u32; 0]>::default().iter()));
    }
}
