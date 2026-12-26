use serde_json::Value;
use xrf_game_presentation::GameSoundRead;
use xrf_game_server::GameRead;

use crate::control::read::game_read_reply::GameReadReply;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::read::status::game_status_shown::GameStatusShown;

/// State one read runs over: the panels' context, what presentation shows, and the endpoint's sound read.
pub(crate) struct GameReadLine<'a> {
  pub(crate) context: &'a GamePanelContext<'a>,
  /// Reads what presentation shows; only the status read calls it, so others skip the cost.
  pub(crate) show: &'a dyn Fn() -> GameStatusShown,
  /// Last sound read of the control endpoint.
  pub(crate) sound: &'a mut GameSoundRead,
}

impl GameReadLine<'_> {
  /// Failure of loop reads while no game runs.
  pub(crate) const NO_LOOP: &'static str =
    "no game runs: one is still opening, or none was started; console 'start <spawn>' starts one";

  /// Failure when the loop stopped before replying.
  pub(crate) const LOST: &'static str = "the game loop did not answer: it stopped before it read";

  /// Sends `read` to the loop, which answers between ticks, and formats the report with `describe`.
  ///
  /// The reply fails at once when no loop runs, and with [`Self::LOST`] when the loop stops first.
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
