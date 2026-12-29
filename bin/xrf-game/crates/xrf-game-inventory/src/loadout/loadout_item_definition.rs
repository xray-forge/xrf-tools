use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};

/// Line of a loadout: an item, how many of it, and how likely each is.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct LoadoutItemDefinition {
  /// Entity of the item given.
  pub item: DefinitionReference<EntityKind>,
  /// Number of items. Each ammo item is a full box.
  #[field(default = 1, min = 1)]
  pub count: u32,
  /// Chance of each item, drawn as the loadout is given.
  #[field(default = 1.0, above = 0, max = 1)]
  pub chance: f32,
}
