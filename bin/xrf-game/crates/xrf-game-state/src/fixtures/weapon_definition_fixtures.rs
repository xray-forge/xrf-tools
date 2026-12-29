use std::sync::Arc;

use xrf_game_config::ConfigFile;
use xrf_game_definition::{DefinitionIssues, DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_weapons::WeaponDefinitions;

use crate::spawn::game_definitions::GameDefinitions;

/// Reads the weapons and rounds of `definitions` for the sections of `system` and asserts that they have no issue.
pub fn read_weapon_definitions(system: &ConfigFile, definitions: &str) -> Arc<WeaponDefinitions> {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    GameDefinitions::list_kinds(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("weapons.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  );
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, Some(system));
  let issues: DefinitionIssues = loader.finish();

  assert!(issues.is_empty(), "{issues:?}");

  definitions.weapons
}
