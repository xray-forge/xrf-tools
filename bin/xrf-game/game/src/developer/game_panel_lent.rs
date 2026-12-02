use std::sync::{Arc, Mutex};
use std::time::Instant;

use xrf_game_developer::DeveloperViewClick;
use xrf_game_loop::{GameLoop, LoopPace};
use xrf_game_objects::ObjectId;
use xrf_game_settings::GameSettingsStore;
use xrf_renderer::RenderFrameReport;

use crate::layer::game_layer_context::GameLayerContext;
use crate::memory::game_process_memory::GameProcessMemory;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_pick_view::GamePickView;
use crate::run::game_running::GameRunning;
use crate::sound::game_sound_server::GameSoundServer;
use crate::sound::game_sound_view::GameSoundView;
use crate::state::game_state::GameState;
use crate::timing::game_main_times::GameMainTimes;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_view::GameWeatherView;

/// What every panel source may read as it fills its panel, and nothing a panel does not read, lent for one build: the
/// layer context's settings store, its view's recent frame times and weather report, where a click picks and where the
/// level's sound is reported, its flow's running loop with its pace, weather, audio and A-Life's history, the object
/// asked to inspect and the view's latest frame report, the process's memory as last read, what the main thread's work
/// costs, with the developer layer's click on the view and the build's clock. Each source takes what it needs and none
/// waits on any of it longer than a short lock or the audio's answer. What presentation shows beside the panels (what
/// the view follows, window input, what is drawn) is read from the layer context by whoever shows it.
pub(crate) struct GamePanelLent<'a> {
  /// The run's settings.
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
  /// How the running game's loop moves, as the developer layer's build read it into its presentation status
  /// (`GamePresentationStatus`), so a panel shows the pace the readout and the bar show; none while no game runs, and
  /// outside a build.
  pub pace: Option<LoopPace>,
  /// The running game's weather, as presentation last asked it; none while no game runs.
  pub weather: Option<&'a GameWeather>,
  /// The audio the running game's level plays through; none while no game runs.
  pub audio: Option<&'a dyn GameSoundServer>,
  /// What A-Life told the running game, as play kept it; none while no game runs.
  pub alife_history: Option<&'a GameAlifeHistory>,
  /// The latest frame report the renderer sent, shared with every other reader; none before the first.
  pub frame_report: Option<Arc<RenderFrameReport>>,
  /// The last left click on the view through the open drawer since the last build, none where none came.
  pub click: Option<DeveloperViewClick>,
  /// The object the console or a panel last asked to inspect, none before the first.
  pub inspected: Option<ObjectId>,
  /// The process's memory as last read, at most a second ago; none where the read failed or before the first.
  pub process_memory: Option<GameProcessMemory>,
  /// What the main thread's iterations and the developer layer's builds cost, as last recorded.
  pub main_times: &'a GameMainTimes,
  /// The build's clock.
  pub now: Instant,
}

impl<'a> GamePanelLent<'a> {
  /// What `context` lends the panels at `now`, its view's latest frame report among it; no click and no pace, which a
  /// build lends from its presentation status.
  pub(crate) fn of(context: &'a GameLayerContext<'_>, now: Instant) -> Self {
    let running: Option<&'a GameRunning> = context.flow.get_running();

    Self {
      settings: &context.settings,
      frame_times: context.view.get_frame_times(),
      weather_view: context.view,
      pick_view: context.view,
      sound_view: context.view,
      game_loop: running.map(GameRunning::get_loop),
      pace: None,
      weather: running.map(GameRunning::get_weather),
      audio: running.map(|running| running.get_audio() as &dyn GameSoundServer),
      alife_history: running.map(GameRunning::get_alife_history),
      frame_report: context.view.get_frame_report(),
      click: None,
      inspected: context.panels.get_inspected(),
      process_memory: context.memory.get_last(),
      main_times: &context.main_times,
      now,
    }
  }
}
