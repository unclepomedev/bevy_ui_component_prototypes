use super::Scenario;
use bevy::{
    asset::{AssetLoader, LoadContext, io::Reader},
    prelude::*,
    reflect::TypePath,
};
use ron::de::from_bytes as ron_from_bytes;

/// Loads a [`Scenario`] from a `*.scenario.ron` file.
#[derive(Default, TypePath)]
pub(super) struct ScenarioLoader;

impl AssetLoader for ScenarioLoader {
    type Asset = Scenario;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Scenario, BevyError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(ron_from_bytes(&bytes)?)
    }

    fn extensions(&self) -> &[&str] {
        &["scenario.ron"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{text_box::Speaker, typewriter::TextTone};
    use ron::de::from_str as ron_from_str;

    fn demo() -> Scenario {
        ron_from_bytes(include_bytes!("../../assets/scenarios/demo.scenario.ron")).unwrap()
    }

    #[test]
    fn the_demo_file_is_a_scenario() {
        let scenario = demo();
        assert_eq!(scenario.pages.len(), 3);
        assert_eq!(scenario.pages[0].speaker, Speaker::named("案内人"));
        assert_eq!(
            scenario.pages[1].passage.plain_text(),
            "ここは……どこですか？"
        );
        assert_eq!(
            scenario.pages[1].passage.runs().nth(1),
            Some(("どこ", TextTone::Emphasis))
        );
        assert_eq!(scenario.pages[2].speaker, Speaker::default());
    }

    #[test]
    fn a_misspelled_field_is_an_error() {
        let text = r#"(pages: [(speeker: None, passage: [])])"#;
        assert!(ron_from_str::<Scenario>(text).is_err());
    }

    #[test]
    fn a_misspelled_field_of_a_text_is_an_error() {
        let text = r#"(pages: [(speaker: None, passage: [Text(text: "a", tnoe: Emphasis)])])"#;
        assert!(ron_from_str::<Scenario>(text).is_err());
    }
}
