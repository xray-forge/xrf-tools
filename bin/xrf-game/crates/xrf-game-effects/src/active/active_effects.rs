use xrf_game_objects::{StateDigest, StateHasher};

use crate::active::active_effect::ActiveEffect;

/// The effects on one creature, a row of the world, in the order they were first put on; a stack group holds one.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ActiveEffects {
  pub effects: Vec<ActiveEffect>,
}

impl StateDigest for ActiveEffects {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { effects } = self;

    effects.digest(hasher);
  }
}
