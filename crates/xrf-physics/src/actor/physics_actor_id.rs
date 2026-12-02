use oxijolt::CharacterId;

/// Actor handle, valid only in the [`crate::PhysicsWorld`] that created it and until removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhysicsActorId(pub(crate) CharacterId);

impl PhysicsActorId {
  /// Returns the engine's actor number, starting at 1 and never reused within a world. Actors of different worlds can
  /// share a number, though their ids never compare equal.
  pub fn get_raw(self) -> u32 {
    self.0.to_raw()
  }
}
