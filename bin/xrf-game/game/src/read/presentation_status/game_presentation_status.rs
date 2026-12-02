use std::time::Instant;

use xrf_game_loop::{LoopFrame, LoopPace};

use crate::layer::game_layer_context::GameLayerContext;
use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;
use crate::read::presentation_status::game_presentation_status_tools::GamePresentationStatusTools;
use crate::read::presentation_status::game_presentation_status_view::GamePresentationStatusView;
use crate::state::game_frame::GameFrame;

/// Game state as presentation holds it at one instant: running game, view, developer tools and window input. Built once
/// on the main thread and rendered by the status read, capture metadata and frame readout, so all three read each fact
/// from the same field. Nothing of it is sent to the loop or recorded.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePresentationStatus {
  /// Instant of the read, at which a free camera position is taken.
  pub at: Instant,
  /// Running game state; `None` while no game runs.
  pub game: Option<GamePresentationStatusGame>,
  /// View state.
  pub view: GamePresentationStatusView,
  /// Developer tools state.
  pub tools: GamePresentationStatusTools,
  /// Whether window keyboard and mouse input plays.
  pub is_window_input: bool,
}

impl GamePresentationStatus {
  /// Reads the state of `context` at `now`.
  pub(crate) fn read(context: &GameLayerContext<'_>, now: Instant) -> Self {
    Self {
      at: now,
      game: context
        .flow
        .get_running()
        .map(|running| GamePresentationStatusGame::read(running, now)),
      view: GamePresentationStatusView::read(context, now),
      tools: GamePresentationStatusTools::read(&context.panels),
      is_window_input: context.window_input.is_playing(),
    }
  }

  /// Returns the loop simulation state; `None` while no game runs.
  pub(crate) fn get_sim_state(&self) -> Option<&LoopPace> {
    self.game.as_ref().map(|game| &game.sim_state)
  }

  /// Returns the latest loop frame; `None` while no game runs or before the first frame.
  pub(crate) fn get_latest(&self) -> Option<&LoopFrame<GameFrame>> {
    self.game.as_ref().and_then(|game| game.latest.as_deref())
  }
}
