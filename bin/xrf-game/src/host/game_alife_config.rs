use xrf_game_alife::AlifeSettings;

use crate::time::game_clock::GameClock;

/// Tree's `[alife]` settings: A-Life's own and the game clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameAlifeConfig {
  pub(crate) settings: AlifeSettings,
  pub(crate) clock: GameClock,
}
