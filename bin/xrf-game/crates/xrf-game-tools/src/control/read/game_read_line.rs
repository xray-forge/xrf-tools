use serde_json::Value;
use xrf_game_presentation::GameSoundRead;
use xrf_game_server::GameRead;

use crate::control::read::game_read_reply::GameReadReply;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::read::status::game_status_shown::GameStatusShown;

/// What one read runs over: what the developer panels are lent, what presentation shows for the status, and the
/// control endpoint's own sound read.
pub(crate) struct GameReadLine<'a> {
  pub(crate) context: &'a GamePanelContext<'a>,
  /// Assembles what presentation shows, called by the status alone, so other reads skip that cost.
  pub(crate) show: &'a dyn Fn() -> GameStatusShown,
  /// The sound as control last read it.
  pub(crate) sound: &'a mut GameSoundRead,
}

impl GameReadLine<'_> {
  /// Answer to loop reads while no game runs: one opening, or none started.
  pub(crate) const NO_LOOP: &'static str =
    "no game runs: one is still opening, or none was started; console 'start <spawn>' starts one";

  /// Answer when the loop stopped before replying.
  pub(crate) const LOST: &'static str = "the game loop did not answer: it stopped before it read";

  /// Asks the loop `read`, formatted by `describe` once answered between ticks, or [`Self::LOST`] if it stopped; at
  /// once when no loop runs.
  pub(crate) fn ask<Q: GameRead>(
    &self,
    read: Q,
    describe: impl FnOnce(Q::Report) -> Result<Value, String> + 'static,
  ) -> GameReadReply {
    match self.context.game_loop {
      Some(game_loop) => GameReadReply::Later(read.ask(game_loop, describe, Self::LOST)),
      None => GameReadReply::Now(Err(String::from(Self::NO_LOOP))),
    }
  }
}
