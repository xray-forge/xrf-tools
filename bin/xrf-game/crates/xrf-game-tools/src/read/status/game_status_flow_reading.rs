use serde::Serialize;

use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;

/// Where play stands whatever the game: the flow stage, whether the menu shows, whether window input plays, whether the
/// game is in the background, whether its window is drawn while hidden and whether the run is a development one. A
/// status read answers it alone while no game loop runs, and every full status holds it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameStatusFlowReading {
  /// Flow stage: `menu` with no game, `loading` or `playing`.
  pub(crate) flow: &'static str,
  /// Whether the menu shows: with no game, or over a game it holds paused.
  pub(crate) menu_open: bool,
  /// Window keyboard and mouse input: `on`, or `off` while only control endpoint input plays.
  pub(crate) window_input: &'static str,
  /// Whether the game is in the background, heard at the background share and drawn at the background frame rate: its
  /// window unfocused, minimised or hidden while window input plays; never while it is off.
  pub(crate) background: bool,
  /// Whether the window is drawn while hidden, covered or minimised on macOS (`--draw-hidden`, which the MCP bridge
  /// passes), so loads settle and captures answer wherever it is.
  pub(crate) draw_hidden: bool,
  /// Whether the game has no window on any screen (`--offscreen`): it is drawn as a shown one is and seen in captures
  /// alone.
  pub(crate) offscreen: bool,
  /// Whether the run is a development one (`--development`, else the build's: on with debug assertions), running the
  /// development commands; menu and game alike.
  pub(crate) development: bool,
}

impl GameStatusFlowReading {
  /// Window input value while it plays, as `game_start` and console `window_input` name it.
  const ON: &'static str = "on";

  /// Window input value while it plays nothing.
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
