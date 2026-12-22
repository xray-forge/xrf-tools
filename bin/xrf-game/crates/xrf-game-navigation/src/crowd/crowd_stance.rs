/// How a body stands to others it meets, the one that keeps its way first.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CrowdStance {
  /// The player's, which goes by keys: nobody asks it to give way.
  Player,
  /// Going nowhere: others go round it, or ask it to give way.
  Standing,
  /// On its way to a goal.
  Walking,
  /// Making way for another.
  GivingWay,
}
