use crate::logic::wake::world_read::WorldRead;

/// What the answer of a function depends on, beside the entity it is asked of. It decides whether a rule or a
/// transition can wait for a condition on it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GameFunctionRead {
  /// A part of the world that tells when it changes.
  Tracked(WorldRead),
  /// Nothing that changes: an object answers the same for as long as it exists.
  Constant,
  /// Something that changes without telling, such as every tick. A condition on it may only guard.
  Untracked,
}
