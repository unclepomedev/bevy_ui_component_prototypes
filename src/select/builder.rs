use super::components::{
    InitialOption, LabelSpawner, Select, SelectArrow, SelectContent, SelectKey, SelectLabels,
    SelectList, SelectOptions, SelectPopup, SelectRequest, SelectRow, SelectTrigger, arrow,
    content_node,
};
use crate::{
    button::ButtonLabel, common::picking::pass_through, scroll_indicator::scroll_indicator,
};
use bevy::{
    ecs::{relationship::RelatedSpawner, spawn::SpawnWith},
    prelude::*,
    ui::InteractionDisabled,
    ui_widgets::ValueChange,
};
use std::sync::Arc;

/// Adds a bundle to a part of the select. A `Fn`, as one is applied to every row.
type Extra = Box<dyn Fn(&mut EntityWorldMut) + Send + Sync>;

fn extra<B: Bundle + Clone>(bundle: B) -> Extra {
    Box::new(move |entity: &mut EntityWorldMut| {
        entity.insert(bundle.clone());
    })
}

/// A select over the values of type `V`. Nothing is chosen at first.
pub fn select<V: SelectKey>() -> SelectBuilder<V> {
    SelectBuilder {
        values: Vec::new(),
        labels: Vec::new(),
        disabled: Vec::new(),
        placeholder: None,
        selected: None,
        trigger_extras: Vec::new(),
        row_extras: Vec::new(),
    }
}

pub struct SelectBuilder<V: SelectKey> {
    values: Vec<V>,
    labels: Vec<LabelSpawner>,
    disabled: Vec<bool>,
    placeholder: Option<LabelSpawner>,
    selected: Option<V>,
    trigger_extras: Vec<Extra>,
    row_extras: Vec<Extra>,
}

fn spawner<L: Bundle + Clone>(label: L) -> LabelSpawner {
    Arc::new(move |entity: &mut EntityWorldMut| {
        entity.insert(label.clone());
    })
}

fn choice_request<V: SelectKey>(values: Vec<V>) -> SelectRequest {
    SelectRequest {
        emit: Arc::new(
            move |commands: &mut Commands, select: Entity, index: usize| {
                if let Some(value) = values.get(index) {
                    commands.trigger(ValueChange {
                        source: select,
                        value: value.clone(),
                        is_final: true,
                    });
                }
            },
        ),
    }
}

impl<V: SelectKey> SelectBuilder<V> {
    /// Adds one option. The labels of different options may be of different types.
    /// The label is spawned again every time the option is shown, which is why it has to be `Clone`.
    pub fn option<L: Bundle + Clone>(self, value: V, label: L) -> Self {
        self.push(value, label, false)
    }

    /// Adds an option that is shown but cannot be chosen from the list. The arrow keys still pass over it, but
    /// it is not highlighted and Enter does nothing there. It can still be the chosen option (`selected`).
    pub fn option_disabled<L: Bundle + Clone>(self, value: V, label: L) -> Self {
        self.push(value, label, true)
    }

    fn push<L: Bundle + Clone>(mut self, value: V, label: L, disabled: bool) -> Self {
        self.values.push(value);
        self.labels.push(spawner(label));
        self.disabled.push(disabled);
        self
    }

    /// Adds the options of `items`, in order. Their labels are of one type; use `option` to mix.
    pub fn options<L: Bundle + Clone>(self, items: impl IntoIterator<Item = (V, L)>) -> Self {
        self.options_with_disabled(
            items
                .into_iter()
                .map(|(value, label)| (value, label, false)),
        )
    }

    /// Like `options`, with whether each option is disabled (see `option_disabled`).
    pub fn options_with_disabled<L: Bundle + Clone>(
        mut self,
        items: impl IntoIterator<Item = (V, L, bool)>,
    ) -> Self {
        for (value, label, disabled) in items {
            self = self.push(value, label, disabled);
        }
        self
    }

    /// Shown while nothing is chosen.
    pub fn placeholder<L: Bundle + Clone>(mut self, label: L) -> Self {
        self.placeholder = Some(spawner(label));
        self
    }

    /// The initial choice. A value that is not one of the options leaves nothing chosen.
    /// Later changes are the app's to apply.
    pub fn selected(mut self, value: V) -> Self {
        self.selected = Some(value);
        self
    }

    /// Adds `bundle` to the trigger entity. Can be called more than once.
    pub fn trigger_bundle(mut self, bundle: impl Bundle + Clone) -> Self {
        self.trigger_extras.push(extra(bundle));
        self
    }

    /// Adds `bundle` to the row entity of every option. Can be called more than once.
    /// The bundle must not change the hierarchy (e.g. `ChildOf`): the select owns its rows.
    pub fn row_bundle(mut self, bundle: impl Bundle + Clone) -> Self {
        self.row_extras.push(extra(bundle));
        self
    }

    pub fn build(self) -> impl Bundle {
        let Self {
            values,
            labels,
            disabled,
            placeholder,
            selected,
            trigger_extras,
            row_extras,
        } = self;
        let option_labels = labels.clone();
        let request = choice_request(values.clone());
        (
            Select,
            InitialOption { value: selected },
            SelectOptions { values },
            request,
            SelectLabels {
                options: labels,
                placeholder,
            },
            Children::spawn(SpawnWith(move |parent: &mut RelatedSpawner<ChildOf>| {
                spawn_trigger(parent, &trigger_extras);
                spawn_popup(parent, &option_labels, &disabled, &row_extras);
            })),
        )
    }
}

fn spawn_trigger(parent: &mut RelatedSpawner<ChildOf>, extras: &[Extra]) {
    let mut entity = parent.spawn(SelectTrigger);
    for extra in extras {
        extra(&mut entity);
    }
    entity.with_children(|trigger| {
        trigger.spawn((SelectContent, content_node(), pass_through()));
        trigger.spawn((
            SelectArrow,
            arrow(),
            BorderColor::all(Color::NONE),
            pass_through(),
        ));
    });
}

fn spawn_popup(
    parent: &mut RelatedSpawner<ChildOf>,
    labels: &[LabelSpawner],
    disabled: &[bool],
    extras: &[Extra],
) {
    parent.spawn(SelectPopup).with_children(|popup| {
        popup.spawn(SelectList).with_children(|list| {
            for (index, (spawn_label, &disabled)) in labels.iter().zip(disabled).enumerate() {
                let mut row = list.spawn(SelectRow { index });
                if disabled {
                    row.insert(InteractionDisabled);
                }
                for extra in extras {
                    extra(&mut row);
                }
                row.with_children(|row| spawn_option_label(row, spawn_label));
            }
        });
        popup.spawn(scroll_indicator());
    });
}

fn spawn_option_label(row: &mut RelatedSpawner<ChildOf>, spawn_label: &LabelSpawner) {
    let mut label = row.spawn_empty();
    spawn_label(&mut label);
    // Unseen until the style sync colors it; a default `TextColor` is white.
    label.insert((ButtonLabel, TextColor(Color::NONE), pass_through()));
}
