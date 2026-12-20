use std::time::Instant;

use xrf_game_loop::{LoopFrame, LoopPace};
use xrf_game_presentation::GameLayerContext;
use xrf_game_server::GameFlowStage;
use xrf_game_state::GameFrame;

use crate::game_tools_state::GameToolsState;
use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;
use crate::read::presentation_status::game_presentation_status_tools::GamePresentationStatusTools;
use crate::read::presentation_status::game_presentation_status_view::GamePresentationStatusView;

/// Game state as presentation holds it at one instant: flow and menu, running game, view, developer tools, window
/// input, whether the game is in the background and whether the run is a development one. Built once on the main thread
/// and rendered by the status read, capture metadata and frame readout, so all three read each fact from the same
/// field. Nothing of it is sent to the loop or recorded.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePresentationStatus {
  /// Instant of the read, at which a free camera position is taken.
  pub(crate) at: Instant,
  /// Flow stage: the menu with no game, a load, or a game played.
  pub(crate) flow: GameFlowStage,
  /// Whether the menu shows, with no game or over one it holds.
  pub(crate) is_menu_open: bool,
  /// Running game state; `None` while no game runs.
  pub(crate) game: Option<GamePresentationStatusGame>,
  /// View state.
  pub(crate) view: GamePresentationStatusView,
  /// Developer tools state.
  pub(crate) tools: GamePresentationStatusTools,
  /// Whether window keyboard and mouse input plays.
  pub(crate) is_window_input: bool,
  /// Whether the game is in the background: its window unfocused, minimised or hidden while window input plays.
  pub(crate) is_background: bool,
  /// Whether the window is drawn while hidden (`--draw-hidden`).
  pub(crate) is_drawn_hidden: bool,
  /// Whether the window is on no screen (`--offscreen`).
  pub(crate) is_offscreen: bool,
  /// Whether the run is a development one (`--development`).
  pub(crate) is_development: bool,
}

impl GamePresentationStatus {
  /// Reads the state of `context` and the tools' `tools` at `now`.
  pub(crate) fn read(context: &GameLayerContext<'_>, tools: &GameToolsState, now: Instant) -> Self {
    Self {
      at: now,
      flow: context.server.get_stage(),
      is_menu_open: context.is_menu_open(),
      game: context
        .flow
        .get_running()
        .zip(context.server.get_simulation())
        .map(|(running, simulation)| GamePresentationStatusGame::read(running, simulation, context.view, now)),
      view: GamePresentationStatusView::read(context, &tools.panels, now),
      tools: GamePresentationStatusTools::of(&tools.panels),
      is_window_input: context.window_input.is_playing(),
      is_background: context.background.is_background(&context.window_input),
      is_drawn_hidden: context.view.is_drawn_hidden(),
      is_offscreen: context.window.is_offscreen(),
      is_development: context.is_development(),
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
