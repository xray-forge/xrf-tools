use std::time::Instant;

use crate::layer::game_layer_context::GameLayerContext;
use crate::read::game_status_measured::GameStatusMeasured;
use crate::read::standing::game_standing::GameStanding;

/// What presentation shows as a status read is taken, read on the main thread from the layer context, which owns it
/// for the developer layer and the control endpoint alike: where the game stands (`GameStanding`), as the readout and a
/// capture's metadata render it too, and what the readout measures (the memory, the loop's tick times and the main
/// thread's). The status reading's one presentation input, assembled for a status read alone.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameStatusShown {
  /// Where the game stands as presentation holds it.
  pub standing: GameStanding,
  /// The memory, the loop's tick times and the main thread's times as the readout shows them.
  pub measured: GameStatusMeasured,
}

impl GameStatusShown {
  /// What `context` shows at `now`.
  pub(crate) fn read(context: &GameLayerContext<'_>, now: Instant) -> Self {
    Self {
      standing: GameStanding::read(context, now),
      measured: GameStatusMeasured::read(context),
    }
  }
}
