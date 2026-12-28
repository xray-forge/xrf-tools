use std::sync::{Arc, Mutex};
use std::time::Instant;

use xrf_cache::AppCache;
use xrf_game_loop::{GameLoop, LoopPace};
use xrf_game_overlay::OverlayViewClick;
use xrf_game_presentation::{
  GameFrameTimes, GameHitchCounts, GameItemCatalog, GameItemIcons, GameLayerContext, GameMainTimes, GameMemoryView,
  GamePickView, GameRunContext, GameRunning, GameSoundServer, GameSoundView, GameWeather, GameWeatherView,
};
use xrf_game_server::{GameAlifeHistory, GameObjectReference, GameSimulation};
use xrf_game_settings::GameSettingsStore;
use xrf_game_state::GameState;
use xrf_process::ProcessMemory;
use xrf_renderer_contract::{RenderDeviceReport, RenderFrameReport};

use crate::game_tools_state::GameToolsState;

/// State the panel sources read during one build.
///
/// No source may wait longer than for a short lock or the audio's answer. State outside panels, such as the view target
/// or drawings, is read from the layer context.
pub(crate) struct GamePanelContext<'a> {
  /// Context of the run.
  pub(crate) run: &'a GameRunContext,
  /// Caches the run opened; `None` when it runs without them.
  pub(crate) cache: Option<&'a AppCache>,
  /// Run settings.
  pub(crate) settings: &'a GameSettingsStore,
  /// Frame time ring, extended by the render thread under its lock.
  pub(crate) frame_times: &'a Mutex<GameFrameTimes>,
  /// Slow frames since the start, by cause.
  pub(crate) hitches: GameHitchCounts,
  /// Weather view, read only by panels that show its report.
  pub(crate) weather_view: &'a dyn GameWeatherView,
  /// Pick view, used only by panels that pick.
  pub(crate) pick_view: &'a dyn GamePickView,
  /// Memory view, used only by readers that show GPU memory sections.
  pub(crate) memory_view: &'a dyn GameMemoryView,
  /// Sound view, read only by panels that show level sound.
  pub(crate) sound_view: &'a dyn GameSoundView,
  /// Running game loop; `None` without a game.
  pub(crate) game_loop: Option<&'a GameLoop<GameState>>,
  /// Loop pace as `GamePresentationStatus` read it for this build, so panels match the readout and menu bar; `None`
  /// without a game or outside a build.
  pub(crate) pace: Option<LoopPace>,
  /// Weather last requested by presentation; `None` without a game.
  pub(crate) weather: Option<&'a GameWeather>,
  /// Level audio; `None` without a game.
  pub(crate) audio: Option<&'a dyn GameSoundServer>,
  /// A-Life history kept by play; `None` without a game.
  pub(crate) alife_history: Option<&'a GameAlifeHistory>,
  /// Latest shared frame report; `None` before the first.
  pub(crate) frame_report: Option<Arc<RenderFrameReport>>,
  /// GPU drawing the view; `None` before one is started.
  pub(crate) device: Option<RenderDeviceReport>,
  /// Last left click on the view since the previous build.
  pub(crate) click: Option<OverlayViewClick>,
  /// Last inspected object; `None` before the first.
  pub(crate) inspected: Option<GameObjectReference>,
  /// Process memory, at most a second old; `None` before the first read or after a failure.
  pub(crate) process_memory: Option<ProcessMemory>,
  /// Last recorded costs of main thread iterations and layer builds.
  pub(crate) main_times: &'a GameMainTimes,
  /// Tree's item catalog; `None` before a load mounted a tree.
  pub(crate) items: Option<&'a Arc<GameItemCatalog>>,
  /// Item pictures the overlay keeps; `None` outside an overlay build.
  pub(crate) item_icons: Option<&'a GameItemIcons>,
  /// Time of the build.
  pub(crate) now: Instant,
}

impl<'a> GamePanelContext<'a> {
  /// Creates the state from `context` and the tools' `tools` at `now`, with the latest frame report.
  ///
  /// The click and the pace are left out; the overlay's build sets them.
  pub(crate) fn of(context: &'a GameLayerContext<'_>, tools: &GameToolsState, now: Instant) -> Self {
    let running: Option<&'a GameRunning> = context.flow.get_running();
    let simulation: Option<&'a GameSimulation> = context.server.get_simulation();

    Self {
      run: &context.run,
      cache: context.cache.as_ref(),
      settings: &context.settings,
      frame_times: context.view.get_frame_times(),
      hitches: context.view.count_hitches(),
      weather_view: context.view,
      pick_view: context.view,
      memory_view: context.view,
      sound_view: context.view,
      game_loop: simulation.map(GameSimulation::get_loop),
      pace: None,
      weather: running.map(GameRunning::get_weather),
      audio: running.map(|running| running.get_audio() as &dyn GameSoundServer),
      alife_history: simulation.map(GameSimulation::get_alife_history),
      frame_report: context.view.get_frame_report(),
      device: context.view.get_device(),
      click: None,
      inspected: tools.panels.get_inspected().cloned(),
      process_memory: tools.memory.get_last(),
      main_times: &context.main_times,
      items: context.server.get_host().map(|host| host.parts.get_items()),
      item_icons: None,
      now,
    }
  }
}
