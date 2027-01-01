/// Effect slot of a particle emitter; only a campfire uses more than `Idle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlacedEffect {
  /// Effect of a static system, a zone's `idle_particles`, or the one effect of any other emitter.
  Idle,
  /// A campfire's `disabled_particles`, played once as it goes out or when it is placed while out.
  Disabled,
  /// A campfire's `enabling_particles`, played while it is lit until the idle effect takes over.
  Enabling,
}

impl PlacedEffect {
  /// Number of effect slots of an emitter.
  pub(crate) const COUNT: usize = 3;

  /// Returns the slot's index, in declaration order.
  pub(crate) fn get_index(self) -> usize {
    self as usize
  }
}
