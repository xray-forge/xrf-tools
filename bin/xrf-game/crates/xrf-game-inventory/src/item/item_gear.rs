use serde::Serialize;
use xrf_game_definition::Definition;

/// What an item gives its owner while it is worn or on the belt, and what an outfit leaves room for.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct ItemGear {
  /// What it adds to what the actor carries: worn in full, on the belt by its condition.
  #[field(default = 0.0, unit = "kilograms")]
  pub carry_weight: f32,
  /// What an outfit adds to what a stalker wearing it carries.
  #[field(default = 0.0, unit = "kilograms")]
  pub npc_carry_weight: f32,
  /// The share of walking's and jumping's stamina cost it leaves.
  #[field(default = 1.0, above = 0, max = 1)]
  pub power_loss: f32,
  /// Artefacts the belt holds with this outfit on.
  #[field(default = 0)]
  pub belt_width: u32,
  /// Whether this outfit leaves room for a helmet.
  #[field(default = true)]
  pub is_helmet_allowed: bool,
  /// Whether this outfit leaves room for a backpack.
  #[field(default = true)]
  pub is_backpack_allowed: bool,
}

impl Default for ItemGear {
  /// Gives nothing, takes nothing and leaves room for everything.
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
