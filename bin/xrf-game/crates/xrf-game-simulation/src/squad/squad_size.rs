/// Range of the number of random members (`npc_in_squad`), from `min` to `max` inclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SquadSize {
  pub min: u32,
  pub max: u32,
}

impl Default for SquadSize {
  /// Returns the default of `sim_squad_scripted:create_npc`.
  fn default() -> Self {
    Self { min: 1, max: 2 }
  }
}
