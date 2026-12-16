use xrf_game_presentation::{GameLayerContext, GameMainTimes, GameRunning};

use crate::game_tools_state::GameToolsState;
use crate::read::status::game_memory_reading::GameMemoryReading;
use crate::timing::game_tick_times::GameTickTimes;

/// Readout measurements taken with a status read: process and GPU memory, loop tick times and main thread times. Read
/// on the main thread from the layer context.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameStatusMeasured {
  /// Process and GPU memory.
  pub(crate) memory: GameMemoryReading,
  /// Loop tick times; `None` while no game runs.
  pub(crate) tick_times: Option<GameTickTimes>,
  /// Main thread iteration and overlay build times.
  pub(crate) main_times: GameMainTimes,
}

impl GameStatusMeasured {
  /// Reads the current measurements from `context` and the tools' `tools`: memory with the latest frame report, the
  /// last published tick times and the last recorded main thread times.
  pub(crate) fn read(context: &GameLayerContext<'_>, tools: &GameToolsState) -> Self {
    Self {
      memory: GameMemoryReading::of(tools.memory.get_last(), context.view.get_frame_report().as_deref()),
      tick_times: context
        .flow
        .get_running()
        .map(|running: &GameRunning| GameTickTimes::read(running.get_simulation().get_loop())),
      main_times: context.main_times.clone(),
    }
  }
}
