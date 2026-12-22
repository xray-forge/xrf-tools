/// System of the simulate phase, in step order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SimulateSystem {
  /// The sounds of the materials player movement met.
  Sound,
  /// The level's physics bodies.
  Physics,
  /// Game time.
  Time,
  /// A-Life's switch, schedule and hooks.
  Alife,
  /// The visuals objects near the player will need online, read ahead on the game's pool.
  ReadAhead,
  /// The cycle each walking creature plays.
  Animation,
  /// The bodies of creatures come online.
  Body,
}
