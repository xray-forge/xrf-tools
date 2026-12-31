/// Outcome of a projectile's way through a tick.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ProjectileOutcome {
  /// It flies on, or lies still.
  Flying,
  /// It hit something that ends it.
  Ended,
  /// It left the level, where nothing sees its end.
  Lost,
}
