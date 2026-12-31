use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_game_contract::fixtures::sound_fixtures::sound_names;
use xrf_game_definition::DefinitionLoader;

use crate::scenario::scenario_definitions::ScenarioDefinitions;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::level::level_contents::LevelContents;

/// Damage types of the fixtures' hits, with the armour, the effects and the pushes of X-Ray's.
pub const DAMAGE_TYPES: &str = "\
[damage_type.burn]
order = 10
armor = flat
armor_share = 0.1
is_bone_scaled = true
push = { rule = shot, creature_shove = 3, knockdown = 3 }

[damage_type.radiation]
order = 40
armor = flat
armor_share = 0.1
takes_health = false
takes_stamina = false
fills = radiation
push = { rule = shot, creature_shove = 3, knockdown = 3 }

[damage_type.cut]
order = 60
armor = flat
is_bone_scaled = true
opens_wound = true
stops_player = true
push = { rule = blow, player_shove = 0.5, creature_shove = 3, knockdown = 3 }

[damage_type.bullet]
order = 70
armor = plates
is_bone_scaled = true
opens_wound = true
push = { rule = shot, creature_shove = 3, knockdown = 3 }

[damage_type.impact]
order = 80
armor = flat
stops_player = true
push = { rule = shot, creature_shove = 3, knockdown = 3 }

[damage_type.explosion]
order = 90
armor = flat
opens_wound = true
push = { rule = blast, shove = 0.5 }
";

/// Reads `definitions` and asserts that they have no issue.
pub fn read_definitions(definitions: &str) -> GameDefinitions {
  let mut loader: DefinitionLoader = create_loader(definitions);
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, None);
  let issues: DefinitionIssues = loader.finish();

  assert!(issues.is_empty(), "{issues:?}");

  definitions
}

/// Returns the issues of `definitions`, each as a line.
pub fn list_issues(definitions: &str) -> Vec<String> {
  let mut loader: DefinitionLoader = create_loader(definitions);

  GameDefinitions::read(&mut loader, None);

  loader.finish().iter().map(ToString::to_string).collect()
}

/// Reads `definitions` as the files of `level` in the game of `game`, with the issues found.
pub fn read_level_contents(definitions: &str, level: &str, game: &GameDefinitions) -> (LevelContents, Vec<String>) {
  let mut loader: DefinitionLoader = create_loader(definitions).with_others(game.get_names().clone());
  let contents: LevelContents = LevelContents::read(&mut loader, level, game);
  let issues: DefinitionIssues = loader.finish();

  (contents, issues.iter().map(ToString::to_string).collect())
}

/// Reads `scenarios` as a file outside the tree of the game `game`, with the issues found.
pub fn read_scenarios(scenarios: &str, game: &GameDefinitions) -> (ScenarioDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = create_loader(scenarios).with_others(game.get_names().clone());
  let read: ScenarioDefinitions = ScenarioDefinitions::read(&mut loader, game);
  let issues: DefinitionIssues = loader.finish();

  (read, issues.iter().map(ToString::to_string).collect())
}

/// Sounds that the definitions of tests name.
pub(crate) const SOUNDS: [&str; 5] = ["ak74_shot", "shot", "missing", "eat", "inv_medkit"];

/// Creates the loader of one file that holds `definitions`, which may name [`SOUNDS`].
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
  .with_others(sound_names(&SOUNDS))
}
