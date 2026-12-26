/// Activity of a creature's body over a step, which sets its stamina cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaminaActivity {
  /// Standing, in the air, or anything else that is not moving on foot (`ConditionStand`).
  Standing,
  /// Walking with accel held (`ConditionWalk` without acceleration).
  Walking,
  Running,
  Sprinting,
}
