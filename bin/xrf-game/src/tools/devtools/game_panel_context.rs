use std::sync::{Arc, Mutex};
use std::time::Instant;

use xrf_game_loop::{GameLoop, LoopPace};
use xrf_game_objects::ObjectId;
use xrf_game_overlay::OverlayViewClick;
use xrf_game_settings::GameSettingsStore;
use xrf_game_state::GameState;
use xrf_renderer_contract::{RenderDeviceReport, RenderFrameReport};

use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_icons::GameItemIcons;
use crate::layer::game_layer_context::GameLayerContext;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_memory_view::GameMemoryView;
use crate::render::game_pick_view::GamePickView;
use crate::run::game_running::GameRunning;
use crate::sound::game_sound_server::GameSoundServer;
use crate::sound::game_sound_view::GameSoundView;
use crate::tools::devtools::game_panels::GamePanels;
use crate::tools::memory::game_memory_watch::GameMemoryWatch;
use crate::tools::memory::game_process_memory::GameProcessMemory;
use crate::tools::timing::game_main_times::GameMainTimes;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_view::GameWeatherView;

/// State lent to panel sources for one build: settings, frame times, weather, pick, memory and sound views, the running loop
/// with pace, weather, audio and A-Life history, the inspected object, frame report and device, process memory, main
/// thread times, the view click and the clock. No source waits longer than a short lock or the audio's answer.
/// Presentation state outside panels (view target, window input, drawings) is read from the layer context by its own
/// users.
pub(crate) struct GamePanelContext<'a> {
  /// Run settings.
  pub settings: &'a GameSettingsStore,
  /// Frame time ring the render thread extends under its lock per report.
  pub frame_times: &'a Mutex<GameFrameTimes>,
  /// Weather view, read only by panels showing its report.
  pub weather_view: &'a dyn GameWeatherView,
  /// Pick view, asked only by panels that pick.
  pub pick_view: &'a dyn GamePickView,
  /// Memory view, asked only by readers showing the GPU memory's sections.
  pub memory_view: &'a dyn GameMemoryView,
  /// Sound view, read only by panels showing level sound.
  pub sound_view: &'a dyn GameSoundView,
  /// Running game loop; `None` without a game.
  pub game_loop: Option<&'a GameLoop<GameState>>,
  /// Loop pace as the build read it into `GamePresentationStatus`, so panels match the readout and menu bar; `None`
  /// without a game or outside a build.
  pub pace: Option<LoopPace>,
  /// Weather presentation last asked for; `None` without a game.
  pub weather: Option<&'a GameWeather>,
  /// Level audio; `None` without a game.
  pub audio: Option<&'a dyn GameSoundServer>,
  /// A-Life history kept by play; `None` without a game.
  pub alife_history: Option<&'a GameAlifeHistory>,
  /// Latest shared frame report; `None` before the first.
  pub frame_report: Option<Arc<RenderFrameReport>>,
  /// GPU the view is drawn on; `None` while no GPU is started.
  pub device: Option<RenderDeviceReport>,
  /// Last left click on the view since the previous build.
  pub click: Option<OverlayViewClick>,
  /// Object last asked to inspect; `None` before the first.
  pub inspected: Option<ObjectId>,
  /// Process memory, at most a second old; `None` before the first read or after a failure.
  pub process_memory: Option<GameProcessMemory>,
  /// Main thread iteration and layer build costs as last recorded; `None` in a game assembled without them.
  pub main_times: Option<&'a GameMainTimes>,
  /// The tree's item catalog; `None` before a load mounted a tree.
  pub items: Option<&'a Arc<GameItemCatalog>>,
  /// Item pictures the overlay keeps; `None` outside an overlay build.
  pub item_icons: Option<&'a GameItemIcons>,
  /// Build clock.
  pub now: Instant,
}

impl<'a> GamePanelContext<'a> {
  /// Creates the lent state from `context` at `now`, including the latest frame report; click and pace come from the
  /// build's presentation status.
  pub(crate) fn of(context: &'a GameLayerContext<'_>, now: Instant) -> Self {
    let running: Option<&'a GameRunning> = context.flow.get_running();

    Self {
      settings: &context.settings,
      frame_times: context.view.get_frame_times(),
      weather_view: context.view,
      pick_view: context.view,
      memory_view: context.view,
      sound_view: context.view,
      game_loop: running.map(GameRunning::get_loop),
      pace: None,
      weather: running.map(GameRunning::get_weather),
      audio: running.map(|running| running.get_audio() as &dyn GameSoundServer),
      alife_history: running.map(GameRunning::get_alife_history),
      frame_report: context.view.get_frame_report(),
      device: context.view.get_device(),
      click: None,
      inspected: context
        .extensions
        .get::<GamePanels>()
        .and_then(GamePanels::get_inspected),
      process_memory: context
        .extensions
        .get::<GameMemoryWatch>()
        .and_then(GameMemoryWatch::get_last),
      main_times: context.extensions.get::<GameMainTimes>(),
      items: context.flow.get_host().map(|host| host.get_items()),
      item_icons: None,
      now,
    }
  }
}
