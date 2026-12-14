/// What a creature's body did over a step, which sets its stamina cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaminaActivity {
  /// Standing still, in the air, or anything else that is not moving on foot (`ConditionStand`).
  Standing,
  /// Walking with accel held (`ConditionWalk`, unaccelerated).
  Walking,
  Running,
  Sprinting,
}
