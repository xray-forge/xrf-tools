use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};

/// Addon item that fits a weapon.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct WeaponAddonFit {
  /// Entity of the item to attach.
  pub item: DefinitionReference<EntityKind>,
  /// Left edge of the addon's picture, measured right from the left edge of the weapon's.
  #[field(default = 0.0, unit = "inventory cells")]
  pub picture_x: f32,
  /// Top edge of the addon's picture, measured down from the top edge of the weapon's.
  #[field(default = 0.0, unit = "inventory cells")]
  pub picture_y: f32,
}
