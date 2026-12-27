use std::sync::Arc;

use xrf_game_serialization::StateSerialize;

/// Motion cycle of a creature: idle, walk or run by its speed, a stagger under a hit, or its death motion. A death
/// motion holds its last frame as the pose of the corpse.
#[derive(Clone, Debug, PartialEq, Eq, StateSerialize)]
pub enum CreatureCycle {
  #[state(tag = 0)]
  Idle,
  #[state(tag = 1)]
  Walk,
  #[state(tag = 2)]
  Run,
  /// Death motion by its name in the libraries of the creature's visual.
  #[state(tag = 3)]
  Death(Arc<str>),
  /// Stagger motion by its name.
  #[state(tag = 4)]
  Stagger(Arc<str>),
}

impl CreatureCycle {
  /// Returns whether this is a death motion.
  pub fn is_death(&self) -> bool {
    matches!(self, Self::Death(_))
  }

  /// Returns the name of the cycle for the debug views: `idle`, `walk`, `run`, `death` or `stagger`.
  pub fn get_label(&self) -> &'static str {
    match self {
      Self::Idle => "idle",
      Self::Walk => "walk",
      Self::Run => "run",
      Self::Death(_) => "death",
      Self::Stagger(_) => "stagger",
    }
  }
}
