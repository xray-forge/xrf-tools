use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};

/// Items of a reward.
#[derive(Debug, Definition)]
pub struct RewardItemDefinition {
  /// Entity of the item given.
  pub item: DefinitionReference<EntityKind>,
  /// Number of items. Each ammo item is a full box.
  #[field(default = 1, min = 1)]
  pub count: u32,
}
