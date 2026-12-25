use xrf_game_definition::{DefinitionIssues, DefinitionLayer, DefinitionLoader, DefinitionSource};

use crate::spawn::game_definitions::GameDefinitions;

/// Reads everything `definitions` defines, without an issue.
pub fn read_definitions(definitions: &str) -> GameDefinitions {
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("definitions.ltx"),
      bytes: definitions.as_bytes().to_vec(),
    }],
  }]);
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, None);
  let issues: DefinitionIssues = loader.finish();

  assert!(issues.is_empty(), "{issues:?}");

  definitions
}
