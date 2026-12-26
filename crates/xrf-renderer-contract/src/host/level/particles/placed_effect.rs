/// Effect slot of a placed particle system; only a campfire uses more than `Idle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacedEffect {
  /// Effect of a static system, or a zone's `idle_particles`.
  Idle,
  /// A campfire's `disabled_particles`, played once as it goes out or when it is placed while out.
  Disabled,
  /// A campfire's `enabling_particles`, played while it is lit until the idle effect takes over.
  Enabling,
}

impl PlacedEffect {
  /// Every slot, in index order.
  pub const ALL: [Self; 3] = [Self::Idle, Self::Disabled, Self::Enabling];

  /// Number of effect slots of an emitter.
  pub const COUNT: usize = Self::ALL.len();

  /// Returns the slot's index, in declaration order.
  pub fn get_index(self) -> usize {
    self as usize
  }
}
