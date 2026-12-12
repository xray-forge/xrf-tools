/// System of the act phase, in step order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActSystem {
  /// Online props and creatures as obstacles in the level physics, before anything moves among them.
  Obstacles,
  /// Movers in the level physics.
  Movement,
  /// Every holder's firearm in hand.
  Weapons,
}
