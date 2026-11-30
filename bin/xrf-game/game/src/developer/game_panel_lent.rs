use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use xrf_game_developer::DeveloperViewClick;
use xrf_game_loop::GameLoop;
use xrf_game_objects::ObjectId;
use xrf_game_settings::GameSettingsStore;
use xrf_renderer::RenderFrameReport;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::layer::game_layer_context::GameLayerContext;
use crate::memory::game_process_memory::GameProcessMemory;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_pick_view::GamePickView;
use crate::run::game_running::GameRunning;
use crate::sound::game_sound_server::GameSoundServer;
use crate::sound::game_sound_view::GameSoundView;
use crate::state::game_state::GameState;
use crate::view::game_viewpoint::GameViewpoint;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_view::GameWeatherView;

/// What every panel source may read as it fills its panel, lent for one build: the layer context's settings store, its
/// view's recent frame times and weather report, where a click picks and where the level's sound is reported, its
/// flow's running loop, weather and audio and what its view follows, the object asked to inspect and the view's latest
/// frame report, whether the window's own input plays, what the tools draw into the view and which picture it shows,
/// the process's memory as last read, with the developer layer's click on the view and the build's clock. Each source
/// takes what it needs and none waits on any of it longer than a short lock or the audio's answer.
pub(crate) struct GamePanelLent<'a> {
  pub settings: &'a GameSettingsStore,
  /// The ring the render thread extends under its lock once a report.
  pub frame_times: &'a Mutex<GameFrameTimes>,
  /// The view the weather plays in, read for its latest report only by a panel that shows it.
  pub weather_view: &'a dyn GameWeatherView,
  /// The view a click on it picks in, asked only by a panel that picks.
  pub pick_view: &'a dyn GamePickView,
  /// The view whose level's sound is reported, read only by a panel that shows it.
  pub sound_view: &'a dyn GameSoundView,
  /// The running game's loop, none while no game runs.
  pub game_loop: Option<&'a GameLoop<GameState>>,
  /// The running game's weather, as presentation last asked it; none while no game runs.
  pub weather: Option<&'a GameWeather>,
  /// The audio the running game's level plays through; none while no game runs.
  pub audio: Option<&'a dyn GameSoundServer>,
  /// The latest frame report the renderer sent, shared with every other reader; none before the first.
  pub frame_report: Option<Arc<RenderFrameReport>>,
  /// The last left click on the view through the open drawer since the last build, none where none came.
  pub click: Option<DeveloperViewClick>,
  /// The object the console or a panel last asked to inspect, none before the first.
  pub inspected: Option<ObjectId>,
  /// What the view follows, which says where the camera the view is drawn through stands.
  pub viewpoint: &'a GameViewpoint,
  /// Whether the window's own keyboard and mouse play.
  pub is_window_input: bool,
  /// The kinds the tools draw into the view.
  pub drawn: &'a BTreeSet<GameDrawKind>,
  /// The picture the view shows.
  pub debug_view: GameDebugView,
  /// The process's memory as last read, at most a second ago; none where the read failed or before the first.
  pub process_memory: Option<GameProcessMemory>,
  pub now: Instant,
}

impl<'a> GamePanelLent<'a> {
  /// What `context` lends the panels at `now`, its view's latest frame report among it; no click.
  pub(crate) fn of(context: &'a GameLayerContext<'_>, now: Instant) -> Self {
    let running: Option<&'a GameRunning> = context.flow.get_running();

    Self {
      settings: &context.settings,
      frame_times: context.view.get_frame_times(),
      weather_view: context.view,
      pick_view: context.view,
      sound_view: context.view,
      game_loop: running.map(GameRunning::get_loop),
      weather: running.map(GameRunning::get_weather),
      audio: running.map(|running| running.get_audio() as &dyn GameSoundServer),
      frame_report: context.view.get_frame_report(),
      click: None,
      inspected: context.panels.get_inspected(),
      viewpoint: context.flow.get_viewpoint(),
      is_window_input: context.window_input.is_playing(),
      drawn: context.panels.get_drawn(),
      debug_view: context.panels.get_debug_view(),
      process_memory: context.memory.get_last(),
      now,
    }
  }
}
