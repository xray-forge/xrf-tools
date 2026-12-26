use xrf_game_archive::Archived;

use crate::active::active_effect::ActiveEffect;

/// Effects on one creature, a row of the world, in the order they were first put on. A stack group has one effect at
/// most.
#[derive(Clone, Debug, Default, Eq, PartialEq, Archived)]
pub struct ActiveEffects {
  pub effects: Vec<ActiveEffect>,
}
