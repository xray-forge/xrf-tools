use serde::Serialize;
use xrf_game_attributes::AttributeModifierDefinition;
use xrf_game_definition::Definition;

/// Item as worn gear: what it changes of its wearer, and the room an outfit leaves.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ItemGear {
  /// Changes to the wearer's attributes, in full from a slot and by the item's condition from the belt.
  pub modifiers: Vec<AttributeModifierDefinition>,
  /// Factor on the stamina cost of walking and jumping.
  #[field(default = 1.0, above = 0, max = 1)]
  pub power_loss: f32,
  /// Artefacts the belt holds while the outfit is worn.
  #[field(default = 0)]
  pub belt_width: u32,
  /// Whether the outfit leaves room for a helmet.
  #[field(default = true)]
  pub is_helmet_allowed: bool,
  /// Whether the outfit leaves room for a backpack.
  #[field(default = true)]
  pub is_backpack_allowed: bool,
}

impl Default for ItemGear {
  /// Creates gear that changes nothing and leaves room for everything.
  fn default() -> Self {
    Self {
      modifiers: Vec::new(),
      power_loss: 1.0,
      belt_width: 0,
      is_helmet_allowed: true,
      is_backpack_allowed: true,
    }
  }
}
