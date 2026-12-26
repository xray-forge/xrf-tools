use serde::Serialize;
use xrf_game_definition::Definition;

/// Effect of an item on its owner while worn or on the belt, and the room an outfit leaves.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct ItemGear {
  /// Carry weight added for the actor, in full while worn and by the item's condition on the belt.
  #[field(default = 0.0, unit = "kilograms")]
  pub carry_weight: f32,
  /// Carry weight an outfit adds for a stalker wearing it.
  #[field(default = 0.0, unit = "kilograms")]
  pub npc_carry_weight: f32,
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
  /// Creates gear without any effect, which leaves room for everything.
  fn default() -> Self {
    Self {
      carry_weight: 0.0,
      npc_carry_weight: 0.0,
      power_loss: 1.0,
      belt_width: 0,
      is_helmet_allowed: true,
      is_backpack_allowed: true,
    }
  }
}
