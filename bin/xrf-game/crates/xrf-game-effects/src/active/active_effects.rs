use xrf_game_archive::Archived;

use crate::active::active_effect::ActiveEffect;

/// The effects on one creature, a row of the world, in the order they were first put on; a stack group holds one.
#[derive(Clone, Debug, Default, Eq, PartialEq, Archived)]
pub struct ActiveEffects {
  pub effects: Vec<ActiveEffect>,
}
