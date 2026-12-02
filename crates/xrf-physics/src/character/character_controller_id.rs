use oxijolt::CharacterId;

/// Character controller handle, valid only in the [`crate::PhysicsWorld`] that created it and until removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharacterControllerId(pub(crate) CharacterId);

impl CharacterControllerId {
  /// Returns the engine's character number, starting at 1 and never reused within a world. Characters of different
  /// worlds can share a number, though their ids never compare equal.
  pub fn get_raw(self) -> u32 {
    self.0.to_raw()
  }
}
