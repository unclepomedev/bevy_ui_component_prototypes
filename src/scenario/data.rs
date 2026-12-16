use crate::{text_box::Speaker, typewriter::Passage};
use bevy::{prelude::*, reflect::TypePath};
use serde::Deserialize;

/// A conversation: pages shown one after another.
#[derive(Asset, TypePath, Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub pages: Vec<Page>,
}

/// What the text box shows at one time. A page without a speaker is narration.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    #[serde(default)]
    pub speaker: Speaker,
    pub passage: Passage,
}
