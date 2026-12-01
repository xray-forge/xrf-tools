use crate::layer::game_layer_context::GameLayerContext;
use crate::read::game_memory_reading::GameMemoryReading;
use crate::run::game_running::GameRunning;
use crate::timing::game_main_times::GameMainTimes;
use crate::timing::game_tick_times::GameTickTimes;

/// What the readout measures of the game as a status read is taken: the process's and the GPU's memory, what the loop's
/// ticks cost, and what the main thread's work costs. Read on the main thread from the layer context, as the readout
/// shows them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameStatusMeasured {
  /// The process's and the GPU's memory as the readout shows them.
  pub memory: GameMemoryReading,
  /// What the loop's ticks cost as the readout shows it, none while no game runs.
  pub tick_times: Option<GameTickTimes>,
  /// What the main thread's iterations and the developer layer's builds cost as the readout shows it.
  pub main_times: GameMainTimes,
}

impl GameStatusMeasured {
  /// What `context` measures now: its memory as last read beside its view's latest frame report, the running game's
  /// tick times as its loop last published them, and the main thread's times as last recorded.
  pub(crate) fn read(context: &GameLayerContext<'_>) -> Self {
    Self {
      memory: GameMemoryReading::of(context.memory.get_last(), context.view.get_frame_report().as_deref()),
      tick_times: context
        .flow
        .get_running()
        .map(|running: &GameRunning| GameTickTimes::read(running.get_loop())),
      main_times: context.main_times.clone(),
    }
  }
}
