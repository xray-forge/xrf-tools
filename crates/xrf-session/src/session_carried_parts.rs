use crate::session_parts::SessionParts;

/// Parts carried from an old snapshot into the next one.
pub struct SessionCarriedParts {
  pub parts: SessionParts,
  /// Sorted names of the parts left behind.
  pub stale: Vec<&'static str>,
}
