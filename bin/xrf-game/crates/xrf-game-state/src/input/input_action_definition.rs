use serde::Serialize;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_inventory::SlotKind;

use crate::input::input_action_kind::InputActionKind;

/// Action that a player binds to a key by its name, which takes the item of a slot in hand.
///
/// Its first keys are those the controls file of the tree gives the name (`bind wpn_2 k2`). Without them it has none
/// until the player binds one.
#[derive(Clone, Debug, Definition, Eq, PartialEq, Serialize)]
#[definition(kind = InputActionKind)]
pub struct InputActionDefinition {
  /// Slots whose items it takes in hand. Each press goes on to the next one that holds an item, and puts the item away
  /// when no other does.
  pub slots: Vec<DefinitionReference<SlotKind>>,
}
