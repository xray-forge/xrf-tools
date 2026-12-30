/// Giver of the immunities that weigh a creature's hits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HitImmunitiesSource {
  /// Creature's definition.
  Creature,
  /// Visual that a stalker wears.
  Visual,
  /// Overrides of the game, for some damage types or all of them.
  Overrides,
}
