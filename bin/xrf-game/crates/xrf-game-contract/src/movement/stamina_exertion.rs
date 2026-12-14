use xrf_game_objects::ObjectId;

use crate::movement::stamina_activity::StaminaActivity;

/// What a creature's body did over a tick that costs stamina, as its movement tells vitals: the activity over the
/// tick's game seconds (`ConditionWalk`, `ConditionStand`) and whether it jumped (`ConditionJump`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaminaExertion {
  pub creature: ObjectId,
  pub activity: StaminaActivity,
  pub game_seconds: f32,
  pub jumped: bool,
}

impl StaminaExertion {
  /// A tick of `creature` standing for no game time, which costs nothing until its movement says what it did.
  pub fn of_creature(creature: ObjectId) -> Self {
    Self {
      creature,
      activity: StaminaActivity::Standing,
      game_seconds: 0.0,
      jumped: false,
    }
  }
}
