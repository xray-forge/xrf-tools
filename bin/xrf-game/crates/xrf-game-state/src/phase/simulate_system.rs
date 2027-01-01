/// System of the simulate phase, in step order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SimulateSystem {
  /// Sounds of the materials movers' steps, jumps and landings met.
  Sound,
  /// Physics bodies of the level.
  Physics,
  /// Game time; the loop's tick moves on only as the step ends.
  Time,
  /// Online switching, offline updates and hooks of A-Life.
  Alife,
  /// Visuals that objects near the player will need online, read ahead on the game's pool.
  ReadAhead,
  /// Motions of creatures.
  Animation,
  /// Bodies of creatures that come online.
  Body,
  /// Who is inside which volume, after everything that moves creatures or takes them offline.
  Volumes,
}
