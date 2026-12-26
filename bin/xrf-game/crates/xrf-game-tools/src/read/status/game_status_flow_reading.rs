use serde::Serialize;

use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;

/// Flow, input and window state of a status read: its whole answer while no game loop runs, and a part of every full
/// status.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameStatusFlowReading {
  /// Flow stage: `menu` without a game, `loading` or `playing`.
  pub(crate) flow: &'static str,
  /// Whether the menu shows, without a game or over a paused one.
  pub(crate) menu_open: bool,
  /// Window keyboard and mouse input: `on`, or `off` while only control endpoint input plays.
  pub(crate) window_input: &'static str,
  /// Whether the game is in the background: its window unfocused, minimised or hidden while window input plays.
  ///
  /// Sound then plays at the background share and frames at the background rate. Never true while window input is off.
  pub(crate) background: bool,
  /// Whether the window is drawn while covered, or minimised on macOS (`--draw-hidden`, passed by the MCP bridge), so
  /// loads settle and captures work.
  pub(crate) draw_hidden: bool,
  /// Whether the game has no window on any screen (`--offscreen`); it is still drawn, and seen only in captures.
  pub(crate) offscreen: bool,
  /// Whether the run is a development one, which runs development commands: `--development`, or by default a build with
  /// debug assertions.
  pub(crate) development: bool,
}

impl GameStatusFlowReading {
  /// Window input value while it plays, as in `game_start` and the console's `window_input`.
  const ON: &'static str = "on";

  /// Window input value while it does not play.
  const OFF: &'static str = "off";

  /// Creates the reading of `presentation`.
  pub(crate) fn of(presentation: &GamePresentationStatus) -> Self {
    Self {
      flow: presentation.flow.get_name(),
      menu_open: presentation.is_menu_open,
      window_input: if presentation.is_window_input {
        Self::ON
      } else {
        Self::OFF
      },
      background: presentation.is_background,
      draw_hidden: presentation.is_drawn_hidden,
      offscreen: presentation.is_offscreen,
      development: presentation.is_development,
    }
  }
}
