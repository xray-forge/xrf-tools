/// System of the act phase, in step order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActSystem {
  /// Player movement in the level physics.
  Movement,
  /// Every holder's firearm in hand.
  Weapons,
}
