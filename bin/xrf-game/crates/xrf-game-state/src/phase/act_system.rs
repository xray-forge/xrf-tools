/// System of the act phase, in step order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActSystem {
  /// Use keys, acting on what each creature looks at before anything moves.
  Interact,
  /// Online props and creatures placed as obstacles in the level physics.
  Obstacles,
  /// Loose items that fall, among the obstacles.
  RigidBodies,
  /// Falls: knocked-down or dead bodies fall, lie and get up among the obstacles.
  Knockdowns,
  /// Movers, moved by their intents in the level physics.
  Movement,
  /// Items that creatures asked to take in hand, before the firearms follow the hands.
  Equip,
  /// Firearms in hand, taking the aim of their holder's intent and the commands of its requests.
  Weapons,
}
