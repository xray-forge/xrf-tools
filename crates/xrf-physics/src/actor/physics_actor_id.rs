use oxijolt::CharacterId;

/// An actor of a [`crate::PhysicsWorld`], valid until it is removed and only in the world that made it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhysicsActorId(pub(crate) CharacterId);

impl PhysicsActorId {
  /// The engine's number for the actor, without its world: 1 for a world's first actor, then on, never reused in a
  /// world. Two worlds that made their actors in the same order give them the same numbers, which an `==` of two ids
  /// never says, as each remembers its world.
  pub fn get_raw(self) -> u32 {
    self.0.to_raw()
  }
}
