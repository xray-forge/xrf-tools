/// System of the act phase, in step order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActSystem {
  /// Each creature's use key acts on what it looks at, before anything moves: an item taken, a holder searched.
  Interact,
  /// Online props and creatures as obstacles in the level physics, before anything moves among them.
  Obstacles,
  /// Bodies knocked down or dead fall, lie and get up, among the obstacles.
  Knockdowns,
  /// Movers in the level physics.
  Movement,
  /// Every holder's firearm in hand.
  Weapons,
}
