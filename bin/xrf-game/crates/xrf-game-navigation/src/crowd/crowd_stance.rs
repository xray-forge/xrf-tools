/// Stance of a body towards others it meets, the one that keeps its way first.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CrowdStance {
  /// Player, moved by keys and never made to give way.
  Player,
  /// Going nowhere. Others go round it, or make it give way.
  Standing,
  /// On its way to a goal.
  Walking,
  /// Making way for another.
  GivingWay,
}
