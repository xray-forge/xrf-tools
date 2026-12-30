//! Facts the tests' condlists read as info portions.

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_facts::{FactDefinition, FactDefinitions};

/// Loads the facts of `text`.
pub(crate) fn declare_facts(text: &str) -> FactDefinitions {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<FactDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("facts.ltx"),
        bytes: text.as_bytes().to_vec(),
      }],
    }],
  );

  FactDefinitions::read(&mut loader)
}
