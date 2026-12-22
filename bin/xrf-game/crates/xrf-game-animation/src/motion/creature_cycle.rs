use std::sync::Arc;

use xrf_game_archive::Archived;

/// The cycle a creature plays: idle, walking or running by how fast it moves, a stagger under a hit, or the death
/// motion it fell by, held on its last frame as the corpse's pose.
#[derive(Clone, Debug, PartialEq, Eq, Archived)]
pub enum CreatureCycle {
  #[archived(tag = 0)]
  Idle,
  #[archived(tag = 1)]
  Walk,
  #[archived(tag = 2)]
  Run,
  /// The death motion by name, as the creature's visual's libraries hold it.
  #[archived(tag = 3)]
  Death(Arc<str>),
  /// The motion it staggers by, by name.
  #[archived(tag = 4)]
  Stagger(Arc<str>),
}

impl CreatureCycle {
  /// Returns whether this is a death motion.
  pub fn is_death(&self) -> bool {
    matches!(self, Self::Death(_))
  }

  /// Returns the cycle's name as the debug views show it: `idle`, `walk`, `run`, `death` or
  /// `stagger`.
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
