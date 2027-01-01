/// System of the resolve phase, in step order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolveSystem {
  /// Projectiles in flight, those launched this tick included, whose explosions go off next where they end.
  Projectiles,
  /// The explosions set off, then bullets in flight, including rounds fired and fragments thrown this tick, then the
  /// strikes with weapons that land.
  Ballistics,
  /// Effects, taken off when they end, changed as requested and summed into attribute modifiers before anything reads
  /// them.
  Effects,
  /// Items used this tick; their effects start after those that end this tick are off.
  Uses,
  /// Health, taken by the tick's hits and changed by its instant changes. The dead leave their squads.
  Health,
  /// Shoves and knockdowns by the tick's hits of creatures left alive, and falls of the dead.
  Knockback,
  /// Staggers of creatures still standing that the hits wore down.
  Stagger,
  /// Loot in the tick's dead stalkers, and the cap on corpses.
  Death,
  /// Satiety, alcohol and stamina; stamina is spent by moves and hits after the hits apply, as in `CActorCondition`.
  Vitals,
}
