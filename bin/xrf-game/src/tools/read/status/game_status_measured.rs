use crate::layer::game_layer_context::GameLayerContext;
use crate::run::game_running::GameRunning;
use crate::tools::memory::game_memory_watch::GameMemoryWatch;
use crate::tools::read::status::game_memory_reading::GameMemoryReading;
use crate::tools::timing::game_main_times::GameMainTimes;
use crate::tools::timing::game_tick_times::GameTickTimes;

/// Readout measurements taken with a status read: process and GPU memory, loop tick times and main thread times. Read
/// on the main thread from the layer context.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameStatusMeasured {
  /// Process and GPU memory.
  pub memory: GameMemoryReading,
  /// Loop tick times; `None` while no game runs.
  pub tick_times: Option<GameTickTimes>,
  /// Main thread iteration and overlay build times.
  pub main_times: GameMainTimes,
}

impl GameStatusMeasured {
  /// Reads the current measurements from `context`: memory with the latest frame report, the last published tick times
  /// and the last recorded main thread times.
  pub(crate) fn read(context: &GameLayerContext<'_>) -> Self {
    Self {
      memory: GameMemoryReading::of(
        context
          .extensions
          .get::<GameMemoryWatch>()
          .and_then(GameMemoryWatch::get_last),
        context.view.get_frame_report().as_deref(),
      ),
      tick_times: context
        .flow
        .get_running()
        .map(|running: &GameRunning| GameTickTimes::read(running.get_loop())),
      main_times: context.extensions.get::<GameMainTimes>().cloned().unwrap_or_default(),
    }
  }
}
