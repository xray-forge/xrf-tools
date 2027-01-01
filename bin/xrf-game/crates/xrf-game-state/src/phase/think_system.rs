/// System of the think phase, in step order. Nobody moves during it, so all creatures think over the same tick.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThinkSystem {
  /// Patrols, choosing the next point of each follower's route.
  Patrol,
  /// Formations, sending a squad's followers to their slots.
  Formation,
  /// Positions of all creatures, gathered for the systems after it to find neighbours.
  Crowd,
  /// Requests of blocked creatures for others to step aside.
  GiveWay,
  /// Attacks, pulling triggers and leaping through requests, or striking with the body.
  Attack,
  /// Decisions, each creature's move and reaction worked out once for the systems after it. The dead end here.
  Decide,
  /// Paths of creatures with a goal, kept and searched.
  Path,
  /// Intents, each written whole from the creature's decision and its aim.
  Intent,
}
