use std::time::Instant;

use xrf_game_presentation::GameLayerContext;

use crate::game_tools_state::GameToolsState;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::read::status::game_status_measured::GameStatusMeasured;

/// Presentation state taken with a status read, on the main thread from the layer context that serves both the
/// overlay and the control endpoint. It holds the presentation status and the readout measurements.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameStatusShown {
  /// Game state as presentation holds it.
  pub(crate) presentation_status: GamePresentationStatus,
  /// Memory, loop tick times and main thread times as the readout shows them.
  pub(crate) measured: GameStatusMeasured,
}

impl GameStatusShown {
  /// Reads what `context` and the tools' `tools` show at `now`.
  pub(crate) fn read(context: &GameLayerContext<'_>, tools: &GameToolsState, now: Instant) -> Self {
    Self {
      presentation_status: GamePresentationStatus::read(context, tools, now),
      measured: GameStatusMeasured::read(context, tools),
    }
  }
}
