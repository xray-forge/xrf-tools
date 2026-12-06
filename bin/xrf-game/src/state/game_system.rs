/// System the game state steps, in the loop's step order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameSystem {
  /// Player movement in the level physics.
  Movement,
  /// The player's firearm in hand.
  Weapons,
  /// Bullets in flight through the level.
  Ballistics,
  /// Creatures' health, taken by the hits of the tick.
  Health,
  /// The sounds of the materials player movement met.
  Sound,
  /// Patrol route followers writing move requests.
  Patrol,
  /// Formation slots, a squad's followers writing move requests.
  Formation,
  /// Navigation turning move requests into move targets.
  Navigation,
  /// Locomotion moving creatures toward their move targets.
  Locomotion,
  /// The level's physics bodies.
  Physics,
  /// Game time.
  Time,
  /// A-Life's switch, schedule and hooks.
  Alife,
  /// The cycle each walking creature plays.
  Animation,
  /// The bodies of creatures come online.
  Body,
}
