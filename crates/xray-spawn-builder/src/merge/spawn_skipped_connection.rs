/// A graph point's connection to a level outside the build, left out of the merge; xrAI prints a message for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpawnSkippedConnection {
  pub level: String,
  pub point: String,
  /// Caption of the level the point names.
  pub target_level: String,
}
