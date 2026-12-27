//! Facts the tests' condlists read as info portions.

use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_facts::FactDefinitions;

/// Loads the facts of `text`.
pub(crate) fn declare_facts(text: &str) -> FactDefinitions {
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("facts.ltx"),
      bytes: text.as_bytes().to_vec(),
    }],
  }]);

  FactDefinitions::read(&mut loader)
}
