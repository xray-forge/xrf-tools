/// System of the resolve phase, in step order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolveSystem {
  /// Bullets in flight through the level, those fired this tick included, and the blasts set off.
  Ballistics,
  /// The effects on creatures, counted down and summed into their attribute modifiers before anything reads them.
  Effects,
  /// The items creatures use this tick, whose effects go on after those running counted down.
  Uses,
  /// Creatures' health, taken by the hits of the tick and changed by its instant changes.
  Health,
  /// How the hits of the tick stop, shove and knock down those they left alive, and drop those they killed.
  Knockback,
  /// Which of those still on their feet the hits wore down stagger.
  Stagger,
  /// What the tick's dead stalkers leave: the loot in their bodies, and their corpses kept under a cap.
  Death,
  /// Creatures' stamina, spent by their moves and the hits of the tick.
  Vitals,
}
