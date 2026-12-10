use crate::session_parts::SessionParts;

/// What the next snapshot starts with of an old one's parts.
pub struct SessionCarriedParts {
  pub parts: SessionParts,
  /// Sorted names of the parts left behind, for whoever waits on them.
  pub stale: Vec<&'static str>,
}
