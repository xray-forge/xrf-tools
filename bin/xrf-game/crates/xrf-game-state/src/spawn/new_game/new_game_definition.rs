use xrf_collections::OrderedMap;
use xrf_game_contract::{Difficulty, EntityKind};
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_inventory::LoadoutKind;

use crate::spawn::new_game::new_game_fact_definition::NewGameFactDefinition;
use crate::spawn::new_game::new_game_kind::NewGameKind;

/// Way to start a new game. The one named `default` is what the menu starts, and gives what a start naming no other
/// leaves out. Whoever starts a game may choose any of it otherwise.
#[derive(Clone, Debug, Definition, Eq, PartialEq)]
#[definition(kind = NewGameKind)]
pub struct NewGameDefinition {
  /// Name of a spawn in the tree's `spawns` directory, `all` without one. The game starts on the level of its actor.
  pub spawn: Option<String>,
  /// Difficulty, `stalker` without one.
  pub difficulty: Option<Difficulty>,
  /// Entity the player plays, a creature of the type `actor`, in place of the spawn's own. `system.ltx` needs its
  /// section, as `[actor]` is, for its visual, character, movement and condition.
  pub actor: Option<DefinitionReference<EntityKind>>,
  /// Items the player starts with, in place of its entity's own loadout.
  pub loadout: Option<DefinitionReference<LoadoutKind>>,
  /// Facts that start with another value than their default, each under a name of its own.
  pub facts: OrderedMap<String, NewGameFactDefinition>,
}
