use xrf_game_objects::{StateDigest, StateHasher};

/// The cycle a creature plays by how fast it moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreatureCycle {
  Idle,
  Walk,
  Run,
}

impl StateDigest for CreatureCycle {
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_tag(match self {
      Self::Idle => 0,
      Self::Walk => 1,
      Self::Run => 2,
    });
  }
}
