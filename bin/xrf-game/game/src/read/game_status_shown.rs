use std::collections::BTreeSet;
use std::time::Instant;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::layer::game_layer_context::GameLayerContext;
use crate::read::game_free_camera_reading::GameFreeCameraReading;
use crate::read::game_memory_reading::GameMemoryReading;
use crate::run::game_running::GameRunning;
use crate::timing::game_tick_times::GameTickTimes;
use crate::view::game_followed::GameFollowed;

/// What presentation shows as a status read is taken, read on the main thread from the layer context, which owns it
/// for the developer layer and the control endpoint alike: what the view follows and the free camera where one flies,
/// whether the window's own input plays, what the tools draw into the view and which picture it shows, and the memory
/// and the loop's tick times the readout shows. The status reading's one presentation input, so no part of it is left
/// at a default.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameStatusShown {
  /// What the view follows: `actor` or `free`.
  pub view: &'static str,
  /// The free camera as it stands, none while none flies.
  pub free_camera: Option<GameFreeCameraReading>,
  /// Whether the window's own keyboard and mouse play.
  pub is_window_input: bool,
  /// The kinds the tools draw into the view, by the names `draw` takes.
  pub drawn: Vec<&'static str>,
  /// The picture the view shows, by the name `debug_view` takes.
  pub debug_view: &'static str,
  /// The process's and the GPU's memory as the readout shows them.
  pub memory: GameMemoryReading,
  /// What the loop's ticks cost as the readout shows it, none while no game runs.
  pub tick_times: Option<GameTickTimes>,
}

impl GameStatusShown {
  /// What `context` shows at `now`.
  pub(crate) fn read(context: &GameLayerContext<'_>, now: Instant) -> Self {
    Self::of(
      &context.flow.get_viewpoint().get_followed(),
      now,
      context.window_input.is_playing(),
      context.panels.get_drawn(),
      context.panels.get_debug_view(),
      GameMemoryReading::of(context.memory.get_last(), context.view.get_frame_report().as_deref()),
      context
        .flow
        .get_running()
        .map(|running: &GameRunning| GameTickTimes::read(running.get_loop())),
    )
  }

  /// What is shown with the view following `followed`, a free camera's taken where it stands at `now`, the window's
  /// input playing by `is_window_input`, the tools drawing `drawn` and the view showing `debug_view`, `memory`, and the
  /// loop's `tick_times`.
  pub(crate) fn of(
    followed: &GameFollowed,
    now: Instant,
    is_window_input: bool,
    drawn: &BTreeSet<GameDrawKind>,
    debug_view: GameDebugView,
    memory: GameMemoryReading,
    tick_times: Option<GameTickTimes>,
  ) -> Self {
    Self {
      view: followed.get_name(),
      free_camera: followed
        .get_flight()
        .map(|flight| GameFreeCameraReading::of(flight, now)),
      is_window_input,
      drawn: drawn.iter().map(|kind| kind.get_name()).collect(),
      debug_view: debug_view.get_name(),
      memory,
      tick_times,
    }
  }
}
