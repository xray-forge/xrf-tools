use xrf_game_definition::{DefinitionIssues, DefinitionLayer, DefinitionLoader, DefinitionSource};

use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::level::level_contents::LevelContents;

/// Reads `definitions` and asserts that they have no issue.
pub fn read_definitions(definitions: &str) -> GameDefinitions {
  let mut loader: DefinitionLoader = create_loader(definitions);
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, None);
  let issues: DefinitionIssues = loader.finish();

  assert!(issues.is_empty(), "{issues:?}");

  definitions
}

/// Reads `definitions` as the files of `level` in the game of `game`, with the issues found.
pub fn read_level_contents(definitions: &str, level: &str, game: &GameDefinitions) -> (LevelContents, Vec<String>) {
  let mut loader: DefinitionLoader = create_loader(definitions);
  let contents: LevelContents = LevelContents::read(&mut loader, level, game);
  let issues: DefinitionIssues = loader.finish_among(game.get_names());

  (contents, issues.iter().map(ToString::to_string).collect())
}

/// Creates the loader of one file that holds `definitions`.
pub(crate) fn create_loader(definitions: &str) -> DefinitionLoader {
  DefinitionLoader::new(
    GameDefinitions::list_kinds(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("definitions.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  )
}
