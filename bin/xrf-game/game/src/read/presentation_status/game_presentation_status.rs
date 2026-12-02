use std::time::Instant;

use xrf_game_loop::{LoopFrame, LoopPace};

use crate::layer::game_layer_context::GameLayerContext;
use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;
use crate::read::presentation_status::game_presentation_status_tools::GamePresentationStatusTools;
use crate::read::presentation_status::game_presentation_status_view::GamePresentationStatusView;
use crate::state::game_frame::GameFrame;

/// Where the game stands as presentation holds it at one instant: the running game's side (the level, the seed, the
/// simulation state, the weather cycle, the latest frame, the recording or replay), what the view shows, the
/// developer's tools and whether the window's own input plays. Built on the main thread from the layer context in one
/// place, and rendered as it is by the status read, a capture's metadata and the frame readout, so where two of them
/// name a fact they read it from the same field. Nothing of it is sent to the loop or recorded.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePresentationStatus {
  /// When it was read: where a free camera stands is taken at this instant.
  pub at: Instant,
  /// The running game's side, none while no game runs yet.
  pub game: Option<GamePresentationStatusGame>,
  /// What the view shows.
  pub view: GamePresentationStatusView,
  /// The developer's tools.
  pub tools: GamePresentationStatusTools,
  /// Whether the window's own keyboard and mouse play.
  pub is_window_input: bool,
}

impl GamePresentationStatus {
  /// Where `context` stands at `now`.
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

  /// How the running game's loop moves, none while no game runs.
  pub(crate) fn get_sim_state(&self) -> Option<&LoopPace> {
    self.game.as_ref().map(|game| &game.sim_state)
  }

  /// The running game's latest frame, none while no game runs or before the loop's first frame.
  pub(crate) fn get_latest(&self) -> Option<&LoopFrame<GameFrame>> {
    self.game.as_ref().and_then(|game| game.latest.as_deref())
  }
}
