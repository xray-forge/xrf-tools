/// Random member count range (`npc_in_squad`), `min` to `max` inclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SquadSize {
  pub min: u32,
  pub max: u32,
}

impl Default for SquadSize {
  /// `sim_squad_scripted:create_npc`'s default when none is named.
  fn default() -> Self {
    Self { min: 1, max: 2 }
  }
}
