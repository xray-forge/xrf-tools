use std::fmt;

/// Reason a graph point is left out of the game graph; xrAI prints a message for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnGraphPointRemoval {
  /// Too close to an earlier graph point (`distance_to_sqr < EPS_L`).
  TooClose,
  /// Over no node of the AI map.
  OutsideMap,
  /// Over the node of an earlier graph point.
  SharedNode,
}

impl fmt::Display for SpawnGraphPointRemoval {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(match self {
      Self::TooClose => "too close to another graph point",
      Self::OutsideMap => "outside the AI map",
      Self::SharedNode => "on the same AI node as another graph point",
    })
  }
}
