use crate::Archived;

/// Online row: the object is near enough the actor for online systems (models, physics, AI).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct ObjectOnline {
  /// Tick it went online.
  pub since: u64,
}
