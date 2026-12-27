use xrf_game_serialization::StateSerialize;

/// Creature row for stalkers, monsters and the actor.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct ObjectCreature {
  /// Health from 0, dead, to 1; dead creatures stay online (`CSE_ALifeCreatureAbstract::can_switch_offline`).
  pub health: f32,
}

impl ObjectCreature {
  /// Returns whether the creature has health left.
  pub fn is_alive(&self) -> bool {
    self.health > 0.0
  }
}
