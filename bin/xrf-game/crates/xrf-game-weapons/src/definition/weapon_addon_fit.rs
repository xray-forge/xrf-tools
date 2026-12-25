use xrf_game_contract::ItemKind;
use xrf_game_definition::{Definition, DefinitionReference};

/// An addon item that fits a weapon.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct WeaponAddonFit {
  /// The item that is attached.
  pub item: DefinitionReference<ItemKind>,
  /// How far right of the weapon's picture its own starts.
  #[field(default = 0.0, unit = "inventory cells")]
  pub picture_x: f32,
  /// How far below the top of the weapon's picture its own starts.
  #[field(default = 0.0, unit = "inventory cells")]
  pub picture_y: f32,
}
