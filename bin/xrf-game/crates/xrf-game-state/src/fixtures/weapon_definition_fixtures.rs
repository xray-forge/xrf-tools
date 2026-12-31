use std::sync::Arc;

use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_game_config::ConfigFile;
use xrf_game_contract::fixtures::sound_fixtures::sound_names;
use xrf_game_definition::DefinitionLoader;
use xrf_game_weapons::WeaponDefinitions;

use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, SOUNDS};
use crate::spawn::game_definitions::GameDefinitions;

/// Reads the weapons and rounds of `definitions`, which may name [`DAMAGE_TYPES`] and [`SOUNDS`], for the
/// sections of `system`, and asserts that they have no issue.
pub fn read_weapon_definitions(system: &ConfigFile, definitions: &str) -> Arc<WeaponDefinitions> {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    GameDefinitions::list_kinds(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("weapons.ltx"),
        bytes: format!("{DAMAGE_TYPES}{definitions}").into_bytes(),
      }],
    }],
  )
  .with_others(sound_names(&SOUNDS));
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, Some(system));
  let issues: DefinitionIssues = loader.finish();

  assert!(issues.is_empty(), "{issues:?}");

  definitions.weapons
}
