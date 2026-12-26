use xrf_game_objects::ObjectId;

use crate::movement::stamina_activity::StaminaActivity;

/// Exertion of a creature's body over a tick, from which vitals compute the stamina cost.
///
/// It is the activity over the tick's game seconds (`ConditionWalk`, `ConditionStand`) and whether the body jumped
/// (`ConditionJump`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaminaExertion {
  pub creature: ObjectId,
  pub activity: StaminaActivity,
  pub game_seconds: f32,
  pub jumped: bool,
}

impl StaminaExertion {
  /// Returns the exertion of `creature` standing for no game time, which costs nothing.
  pub fn of_creature(creature: ObjectId) -> Self {
    Self {
      creature,
      activity: StaminaActivity::Standing,
      game_seconds: 0.0,
      jumped: false,
    }
  }
}
