use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// Type of a creature, by which systems choose their rules for it.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CreatureType {
  /// The player's creature.
  Actor,
  /// Human with a character, an inventory and firearms, a trader included.
  Stalker,
  /// Beast or mutant that attacks with its body.
  Monster,
  /// Small ambient animal, such as a crow, which neither fights nor carries anything.
  Critter,
  /// Apparition that rushes the player and vanishes on contact.
  Phantom,
}
