use super::components::{Speaker, TextBox, TextBoxBody, TextBoxName};
use crate::{common::picking::pass_through, typewriter::Passage};
use bevy::{
    ecs::{relationship::RelatedSpawner, spawn::SpawnWith},
    prelude::*,
};

#[derive(Default)]
pub struct TextBoxBuilder {
    speaker: Speaker,
    passage: Passage,
}

/// An empty text box. Insert [`Speaker`] and [`Passage`] to change what it shows.
pub fn text_box() -> TextBoxBuilder {
    TextBoxBuilder::default()
}

impl TextBoxBuilder {
    pub fn speaker(mut self, name: impl Into<String>) -> Self {
        self.speaker = Speaker::named(name);
        self
    }

    pub fn passage(mut self, passage: Passage) -> Self {
        self.passage = passage;
        self
    }

    pub fn build(self) -> impl Bundle {
        (
            TextBox,
            self.speaker,
            self.passage,
            Children::spawn(SpawnWith(|parent: &mut RelatedSpawner<ChildOf>| {
                // Unseen until the first style sync.
                parent.spawn((
                    TextBoxName,
                    Text::default(),
                    TextColor(Color::NONE),
                    pass_through(),
                ));
                parent.spawn((
                    TextBoxBody,
                    Text::default(),
                    TextColor(Color::NONE),
                    pass_through(),
                ));
            })),
        )
    }
}
