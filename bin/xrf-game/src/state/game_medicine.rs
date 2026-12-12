use xrf_game_objects::ObjectId;

/// What an item used does at once to the systems that keep a creature's health and stamina, its instant changes split
/// by owner as `CEntityCondition::ApplyInfluence` hands them on: health and the wound closing to health, power to
/// vitals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameMedicine {
  pub creature: ObjectId,
  /// Health given (`eat_health`).
  pub health: f32,
  /// Stamina given (`eat_power`).
  pub power: f32,
  /// Size each kind of each wound closes by (`wounds_heal_perc`).
  pub wounds: f32,
}

impl GameMedicine {
  /// Nothing yet for `creature`.
  pub fn new(creature: ObjectId) -> Self {
    Self {
      creature,
      health: 0.0,
      power: 0.0,
      wounds: 0.0,
    }
  }

  /// Returns whether it changes nothing.
  pub fn is_empty(&self) -> bool {
    self.health == 0.0 && self.power == 0.0 && self.wounds == 0.0
  }
}
