use std::sync::Arc;

use xrf_game_objects::{StateDigest, StateHasher};

/// The cycle a creature plays: idle, walking or running by how fast it moves, or the death motion it fell by, held on
/// its last frame as the corpse's pose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CreatureCycle {
  Idle,
  Walk,
  Run,
  /// The death motion by name, as the creature's visual's libraries hold it.
  Death(Arc<str>),
}

impl CreatureCycle {
  /// Returns whether this is a death motion.
  pub fn is_death(&self) -> bool {
    matches!(self, Self::Death(_))
  }

  /// Returns the cycle's name as the debug views show it: `idle`, `walk`, `run` or `death`.
  pub fn get_label(&self) -> &'static str {
    match self {
      Self::Idle => "idle",
      Self::Walk => "walk",
      Self::Run => "run",
      Self::Death(_) => "death",
    }
  }
}

impl StateDigest for CreatureCycle {
  fn digest(&self, hasher: &mut StateHasher) {
    match self {
      Self::Idle => hasher.write_tag(0),
      Self::Walk => hasher.write_tag(1),
      Self::Run => hasher.write_tag(2),
      Self::Death(motion) => {
        hasher.write_tag(3);
        motion.digest(hasher);
      }
    }
  }
}
