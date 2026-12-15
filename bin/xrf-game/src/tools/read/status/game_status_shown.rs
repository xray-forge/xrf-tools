use std::time::Instant;

use crate::layer::game_layer_context::GameLayerContext;
use crate::tools::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::tools::read::status::game_status_measured::GameStatusMeasured;

/// Presentation state taken with a status read, on the main thread from the layer context that serves both the
/// overlay and the control endpoint. It holds the presentation status and the readout measurements.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameStatusShown {
  /// Game state as presentation holds it.
  pub presentation_status: GamePresentationStatus,
  /// Memory, loop tick times and main thread times as the readout shows them.
  pub measured: GameStatusMeasured,
}

impl GameStatusShown {
  /// Reads what `context` shows at `now`.
  pub(crate) fn read(context: &GameLayerContext<'_>, now: Instant) -> Self {
    Self {
      presentation_status: GamePresentationStatus::read(context, now),
      measured: GameStatusMeasured::read(context),
    }
  }
}
