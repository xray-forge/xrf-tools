use std::sync::Arc;

use xrf_collections::BTreeMap;

use crate::difficulty::difficulty_choice::DifficultyChoice;
use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::static_data_mut;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_rules::GameRules;
use crate::state::game_state::GameState;

/// Two difficulties: `gameplay`, whose presets choose loot counts, and `my_mod.survival` of five presets, which scale
/// what the player deals.
pub const DIFFICULTIES: &str = "\
[loot_counts.default]
[loot_counts.master]

[difficulty.gameplay]
default = stalker
presets.stalker.death_loot = default
presets.master.death_loot = master

[difficulty.my_mod.survival]
default = normal
presets.story.damage_dealt = 2
presets.easy.damage_dealt = 1.5
presets.normal.damage_dealt = 1
presets.hard.damage_dealt = 0.8
presets.brutal.damage_dealt = 0.5
";

/// Creates the rules that choose `presets`, each a difficulty and its preset.
pub fn choose_presets(presets: &[(&str, &str)]) -> GameRules {
  GameRules {
    difficulties: presets
      .iter()
      .map(|(difficulty, preset)| (String::from(*difficulty), DifficultyChoice::new(*preset)))
      .collect::<BTreeMap<String, DifficultyChoice>>(),
  }
}

/// Returns `state` with the difficulties of `definitions`, each at its default preset.
pub fn with_difficulties(mut state: GameState, definitions: &str) -> GameState {
  let definitions: GameDefinitions = read_definitions(definitions);
  let data = static_data_mut(&mut state);

  data.difficulties = Arc::clone(&definitions.difficulties);
  data.facts = Arc::clone(&definitions.facts);
  definitions.difficulties.complete(&mut state.rules.difficulties);
  state.difficulty = state
    .static_data
    .join_difficulties(&state.rules.difficulties)
    .expect("the default presets");

  state
}
