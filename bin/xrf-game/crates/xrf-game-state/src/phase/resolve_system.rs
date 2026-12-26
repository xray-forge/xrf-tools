/// System of the resolve phase, in step order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolveSystem {
  /// Bullets in flight, including those fired this tick, and the blasts set off.
  Ballistics,
  /// Effects, counted down and summed into attribute modifiers before anything reads them, as `UpdateBoosters` runs
  /// before the condition updates.
  Effects,
  /// Items used this tick; their effects start after the running ones were counted down.
  Uses,
  /// Health, taken by the tick's hits and changed by its instant changes.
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
