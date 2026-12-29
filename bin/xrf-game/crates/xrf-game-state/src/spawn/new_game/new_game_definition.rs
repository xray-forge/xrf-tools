use xrf_collections::OrderedMap;
use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_inventory::LoadoutKind;

use crate::spawn::new_game::new_game_difficulty_definition::NewGameDifficultyDefinition;
use crate::spawn::new_game::new_game_fact_definition::NewGameFactDefinition;
use crate::spawn::new_game::new_game_kind::NewGameKind;

/// Way to start a new game. The one named `default` is what the menu starts, and gives what a start naming no other
/// leaves out. The game starts on the level of its actor. Whoever starts a game may choose any of it otherwise.
#[derive(Clone, Debug, Definition, Eq, PartialEq)]
#[definition(kind = NewGameKind)]
pub struct NewGameDefinition {
  /// Presets of difficulties, each under a name of its own. A difficulty left out starts at its default preset.
  pub difficulties: OrderedMap<String, NewGameDifficultyDefinition>,
  /// Entity the player plays, a creature of the type `actor`, in place of the one placed. `system.ltx` needs its
  /// section, as `[actor]` is, for its visual, character, movement and condition.
  pub actor: Option<DefinitionReference<EntityKind>>,
  /// Items the player starts with, in place of its entity's own loadout.
  pub loadout: Option<DefinitionReference<LoadoutKind>>,
  /// Facts that start with another value than their default, each under a name of its own.
  pub facts: OrderedMap<String, NewGameFactDefinition>,
}
