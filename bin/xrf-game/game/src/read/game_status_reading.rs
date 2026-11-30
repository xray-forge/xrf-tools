use std::collections::BTreeSet;
use std::time::Instant;

use serde::Serialize;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::read::alife::game_alife_status_reading::GameAlifeStatusReading;
use crate::read::game_camera_reading::GameCameraReading;
use crate::read::game_free_camera_reading::GameFreeCameraReading;
use crate::read::game_memory_reading::GameMemoryReading;
use crate::state::game_status::GameStatus;
use crate::view::game_followed::GameFollowed;

/// Where the game stands, as an agent reads it from one status read, the read the console's `status` says as lines:
/// the level, the tick, the time of day as a clock shows it and in game seconds since midnight, the time factor, the
/// actor's camera, what the view follows and the free camera while one flies, where A-Life stands, whether a replay
/// plays, whether the window's own input plays, what the developer's tools draw into the view and which picture it
/// shows, and the memory the readout shows.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameStatusReading<'a> {
  pub level: &'a str,
  pub tick: u64,
  pub time_of_day: String,
  pub time_of_day_s: f32,
  /// Game seconds a real second.
  pub time_factor: f32,
  /// The actor's camera, as the loop's state holds it, whatever the view follows.
  pub camera: GameCameraReading,
  /// What the view follows: `actor` or `free`.
  pub view: &'static str,
  /// The free camera as it stood as the read was taken, none while none flies.
  pub free_camera: Option<GameFreeCameraReading>,
  pub alife: GameAlifeStatusReading,
  /// Whether a recorded session replays, letting live commands go.
  pub is_replaying: bool,
  /// Whether the window's own keyboard and mouse play: `on`, or `off` while only the control endpoint's input does.
  pub window_input: &'static str,
  /// What the developer's tools draw into the view, by the names `draw` takes, so a capture's overlays are known
  /// without reading the console; empty while nothing is.
  pub drawn: Vec<&'static str>,
  /// The picture the view shows, by the name `debug_view` takes, `off` for the normal one, so a capture of a debug
  /// view is not taken for the game as it plays.
  pub debug_view: &'static str,
  /// The process's and the GPU's memory in bytes, as the readout shows them as the read was taken.
  pub memory: GameMemoryReading,
}

impl<'a> GameStatusReading<'a> {
  /// How the window's input is read while it plays, and while it plays nothing, as `game_start` and the console's
  /// `window_input` name it.
  const ON: &'static str = "on";
  const OFF: &'static str = "off";

  /// The reading of `status` in the game showing `level`, replaying a session or not by `is_replaying`, the view
  /// following the actor, the window's input playing and no memory read.
  pub(crate) fn of(status: &GameStatus, level: &'a str, is_replaying: bool) -> Self {
    Self {
      level,
      tick: status.tick,
      time_of_day: status.format_time_of_day(),
      time_of_day_s: status.time_of_day,
      time_factor: status.time_factor,
      camera: GameCameraReading::of(&status.camera),
      view: GameFollowed::Actor.get_name(),
      free_camera: None,
      alife: GameAlifeStatusReading::of(&status.alife),
      is_replaying,
      window_input: Self::ON,
      drawn: Vec::new(),
      debug_view: GameDebugView::Final.get_name(),
      memory: GameMemoryReading::default(),
    }
  }

  /// This reading with the readout's `memory`.
  pub(crate) fn with_memory(self, memory: GameMemoryReading) -> Self {
    Self { memory, ..self }
  }

  /// This reading with the tools drawing `drawn` into the view, and the view showing `debug_view`.
  pub(crate) fn with_drawn(self, drawn: &BTreeSet<GameDrawKind>, debug_view: GameDebugView) -> Self {
    Self {
      drawn: drawn.iter().map(|kind| kind.get_name()).collect(),
      debug_view: debug_view.get_name(),
      ..self
    }
  }

  /// This reading with the window's own input playing or not by `is_window_input`.
  pub(crate) fn with_window_input(self, is_window_input: bool) -> Self {
    Self {
      window_input: if is_window_input { Self::ON } else { Self::OFF },
      ..self
    }
  }

  /// This reading with the view following `followed`, a free camera's taken where it stood at `now`.
  pub(crate) fn with_view(self, followed: &GameFollowed, now: Instant) -> Self {
    Self {
      view: followed.get_name(),
      free_camera: followed
        .get_flight()
        .map(|flight| GameFreeCameraReading::of(flight, now)),
      ..self
    }
  }
}
