use std::sync::Arc;
use std::time::Instant;

use xrf_cache::AppCache;
use xrf_error::XrfResult;
use xrf_game_command::{CommandSignature, CommandValues};
use xrf_game_console::{ConsoleAnswer, ConsoleCompletion, ConsoleReply};
use xrf_game_platform::{PlatformWindow, PlatformWindowCommand};
use xrf_game_server::{
  GameFlowStage, GameFollowedLine, GameLoadId, GameServer, GameServerEffect, GameServerNotice, GameServerSaves,
  GameSimulation,
};
use xrf_game_settings::GameSettingsStore;
use xrf_game_state::{GameControl, GamePauseReason};
use xrf_renderer_contract::RenderDeviceReport;

use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::flight::game_console_flights::GameConsoleFlights;
use crate::console::flight::game_console_request_id::GameConsoleRequestId;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::console::game_console::GameConsole;
use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::input::game_background::GameBackground;
use crate::input::game_input_actions::GameInputActions;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_layer_parts::GameLayerParts;
use crate::load::game_presentation_load::GamePresentationLoad;
use crate::play::game_cursor::GameCursor;
use crate::play::game_flow::GameFlow;
use crate::play::game_quit_reason::GameQuitReason;
use crate::play::timing::game_main_times::GameMainTimes;
use crate::render::game_view::GameView;
use crate::run::game_run_context::GameRunContext;
use crate::run::game_run_game::GameRunGame;
use crate::run::game_run_settings::GameRunSettings;
use crate::save::game_save_thumbnail::GameSaveThumbnail;
use crate::screenshot::game_screenshot_taker::GameScreenshotTaker;

/// State shared by the presentation layers. Play owns it and lends it to each layer in turn.
pub struct GameLayerContext<'a> {
  pub window: &'a mut PlatformWindow,
  pub view: &'a GameView,
  /// Context of the run, kept up to date by play.
  pub run: Arc<GameRunContext>,
  /// Caches the run opened; `None` when it runs without them.
  pub cache: Option<AppCache>,
  /// Settings of the run, also lent to console lines; play applies changes once per frame.
  pub settings: GameSettingsStore,
  /// Game's flow without a window: its loads, its simulation and their notices.
  pub server: GameServer<GamePresentationLoad>,
  /// Server's flow as presentation shows it: the loading view and the running game.
  pub flow: GameFlow,
  /// Window input state, which filters window events and is lent to console lines.
  pub window_input: GameWindowInput,
  /// Background state, updated from every window event.
  pub background: GameBackground,
  /// Costs of the main thread's work, recorded by play and the overlay.
  pub main_times: GameMainTimes,
  /// Taker of screenshots, supplied by the assembly.
  pub screenshot_taker: Box<dyn GameScreenshotTaker>,
  console: GameConsole,
  /// Console lines waiting for their answers.
  console_flights: GameConsoleFlights,
  /// Reason a layer ended play; `None` while it goes on.
  quitting: Option<GameQuitReason>,
}

impl<'a> GameLayerContext<'a> {
  /// Creates the context over `window` and `view` from `parts`, with no game and nothing timed.
  pub fn new(window: &'a mut PlatformWindow, view: &'a GameView, parts: GameLayerParts) -> Self {
    let GameLayerParts {
      run,
      cache,
      settings,
      server,
      window_input,
      console,
      screenshot_taker,
    } = parts;
    let background: GameBackground = GameBackground::of_window(window);

    Self {
      window,
      view,
      run,
      cache,
      settings,
      server,
      flow: GameFlow::default(),
      window_input,
      background,
      main_times: GameMainTimes::default(),
      screenshot_taker,
      console,
      console_flights: GameConsoleFlights::default(),
      quitting: None,
    }
  }

  /// Times the renderer's start in the view of `launch`, the game the server started at launch.
  pub fn with_launch(mut self, launch: Option<GameLoadId>) -> Self {
    if let Some(load) = launch {
      self.flow.time_renderer(load);
    }

    self
  }

  /// Returns whether this is a development run (`--development`), the only kind that accepts development commands.
  pub fn is_development(&self) -> bool {
    self.run.get_info().is_development
  }

  /// Returns the run's saves, or `None` when it keeps none.
  pub(crate) fn get_saves(&self) -> Option<&GameServerSaves> {
    self.server.get_saves()
  }

  /// Runs console line `text` from `source`, applies its effects on play and keeps it until it is answered.
  ///
  /// Lines show in entry order. An agent takes its answer by the returned id (`take_console_answer`).
  pub fn run_console(&mut self, text: &str, source: GameConsoleSource) -> GameConsoleRequestId {
    self.run_console_by(text, source, |console, play, game| console.execute(play, game, text))
  }

  /// Returns the signature of the command with the whole name `name` (`camera pose`), or `None` for an unknown name.
  ///
  /// The values of `run_values` are read against it.
  pub fn find_signature(&self, name: &str) -> Option<CommandSignature> {
    self.console.find_signature(name)
  }

  /// Runs the command of `signature` with `values` from `source`, as the bridge calls an exposed command.
  ///
  /// It shows as the console line its values write (`camera pose 1 2 3 free`), and is answered as `run_console` is.
  pub fn run_values(
    &mut self,
    signature: &CommandSignature,
    values: &CommandValues,
    source: GameConsoleSource,
  ) -> GameConsoleRequestId {
    let name: String = signature.format_name();

    self.run_console_by(&values.create_line(signature), source, |console, play, game| {
      console.execute_values(play, game, &name, values)
    })
  }

  /// Runs `execute` on the console as the line `text` from `source`, and keeps its reply until it is answered.
  ///
  /// It then applies the requested effects: the server's first, then the screenshots.
  fn run_console_by(
    &mut self,
    text: &str,
    source: GameConsoleSource,
    execute: impl FnOnce(&mut GameConsole, GameConsolePlay<'_>, Option<GameConsoleGame<'_>>) -> ConsoleReply,
  ) -> GameConsoleRequestId {
    let view: &GameView = self.view;
    let flow: GameFlowStage = self.server.get_stage();
    let is_loading: bool = self.server.is_loading();
    let levels: Vec<String> = self.list_levels();
    let actions: GameInputActions = self.collect_actions();
    let hud_visibility: Arc<GameHudVisibility> = Arc::clone(self.flow.get_hud_visibility());
    let reply: ConsoleReply = execute(
      &mut self.console,
      GameConsolePlay {
        source,
        settings: &mut self.settings,
        window_input: &mut self.window_input,
        main_times: &self.main_times,
        flow,
        is_loading,
        levels,
        actions,
        saves: self.server.get_saves(),
        hud_visibility: &hud_visibility,
        frame: Some(GameSaveThumbnail::create_frame(view)),
        is_development: self.run.get_info().is_development,
      },
      self
        .flow
        .get_running_mut()
        .zip(self.server.get_simulation())
        .map(|(running, simulation)| running.lend_console(view, simulation)),
    );

    for effect in self.console.take_server_effects() {
      let Some(effect) = self.server.apply(effect) else {
        continue;
      };

      match effect {
        GameServerEffect::Quit => self.quit(GameQuitReason::Console(source)),
        GameServerEffect::Follow { outcome } => {
          self
            .console_flights
            .follow(GameFollowedLine::new(text, outcome), source);
        }
        // The server applies these itself.
        GameServerEffect::Start { .. }
        | GameServerEffect::Stop
        | GameServerEffect::JumpToLevel { .. }
        | GameServerEffect::PreloadLevel { .. } => {}
      }
    }

    self.take_notices(self.flow.get_camera_manager().get_restored_cut());

    for screenshot in self.console.take_screenshots() {
      screenshot.take(self);
    }

    self.console_flights.begin(text, reply, source, Instant::now())
  }

  /// Silences the game, frees the cursor and hides the window, so a run that ends shows and plays nothing more.
  ///
  /// While a save is being written the hidden window is still drawn, for its thumbnail.
  pub fn leave_screen(&mut self) {
    if let Some(running) = self.flow.get_running() {
      running.mute();
    }

    if self.get_saves().is_some_and(GameServerSaves::is_writing) {
      self.view.draw_hidden();
    }

    GameCursor::Nobody.hand(self.window);

    if let Err(error) = self.window.apply(PlatformWindowCommand::Hide) {
      log::warn!("The window did not hide: {error}");
    }
  }

  /// Stops the running or loading game: the server finishes its save and joins its loop (`GameServer::stop`), then the
  /// view and the flow release the game.
  pub fn stop_game(&mut self) {
    self.server.stop();
    self.take_notices(self.flow.get_camera_manager().get_restored_cut());
  }

  /// Advances the flow by a frame: pumps the server, takes its notices and follows the load's view.
  ///
  /// # Errors
  ///
  /// Returns the error of `GameServer::pump`: a game whose failure is fatal did not open, or a loop did not start or
  /// stopped stepping.
  pub(crate) fn advance_flow(&mut self) -> XrfResult<()> {
    // The pump restores saves, so this is read before it; a restore then waits for its own cut, not an earlier one.
    let restored: u64 = self.flow.get_camera_manager().get_restored_cut();

    self.server.pump()?;
    self.take_notices(restored);
    self.flow.advance(&mut self.server, self.view);

    Ok(())
  }

  /// Notes the game and the GPU in the run's context, for a report made at any later moment.
  pub(crate) fn note_run_state(&self) {
    let game: Option<GameRunGame> = self.server.get_simulation().map(GameRunGame::from);
    let device: Option<RenderDeviceReport> = self.view.get_device();

    self.run.update(|state| {
      state.flow = Some(self.server.get_stage());
      state.game = game;

      // The last one stays while the renderer starts again, when a crash is likely and its report needs the GPU.
      if device.is_some() {
        state.device = device;
      }
    });
  }

  /// Notes the settings in the run's context, once they changed.
  pub(crate) fn note_run_settings(&self) {
    let settings: GameRunSettings = GameRunSettings::from(&self.settings);

    self.run.update(|state| state.settings = Some(settings));
  }

  /// Takes the server's notices into the flow (`GameFlow::take_notices`).
  ///
  /// `restored` is the latest restore cut from before the server's pump.
  fn take_notices(&mut self, restored: u64) {
    let notices: Vec<GameServerNotice<GamePresentationLoad>> = self.server.take_notices();
    let is_background: bool = self.is_background();

    self.flow.take_notices(
      notices,
      &self.server,
      self.view,
      self.settings.get(),
      is_background,
      restored,
    );
  }

  /// Returns whether the menu shows: always without a game, over a game while the menu holds it, never during a load.
  pub fn is_menu_open(&self) -> bool {
    match self.server.get_stage() {
      GameFlowStage::Menu => true,
      GameFlowStage::Loading => false,
      GameFlowStage::Playing => self
        .server
        .get_simulation()
        .is_some_and(|simulation| simulation.get_pace().is_held_by(GamePauseReason::MENU)),
    }
  }

  /// Returns whether the game is in the background under the current window input.
  pub(crate) fn is_background(&self) -> bool {
    self.background.is_background(&self.window_input)
  }

  /// Collects the actions that keys may be bound to: the game's own alone until the tree's definitions are read.
  fn collect_actions(&self) -> GameInputActions {
    self
      .server
      .get_host()
      .map(|host| GameInputActions::new(&host.game.get_definitions().input_actions))
      .unwrap_or_default()
  }

  /// Lists the level names of the running game's graph; empty without a game.
  fn list_levels(&self) -> Vec<String> {
    self
      .server
      .get_simulation()
      .map(GameSimulation::list_level_names)
      .unwrap_or_default()
  }

  /// Polls the pending console lines (`GameConsoleFlights::settle`), once per frame before the layers update.
  pub(crate) fn settle_console(&mut self) {
    self.console_flights.settle(Instant::now());
  }

  /// Takes the answer to agent line `request_id` once it has come.
  pub fn take_console_answer(&mut self, request_id: GameConsoleRequestId) -> Option<ConsoleAnswer> {
    self.console_flights.take_answer(request_id)
  }

  /// Forgets agent line `request_id` (`GameConsoleFlights::forget_answer`).
  pub fn forget_console_answer(&mut self, request_id: GameConsoleRequestId) {
    self.console_flights.forget_answer(request_id);
  }

  /// Completes console line `text` as Tab does, with choices and hints.
  pub fn complete_console(&mut self, text: &str) -> ConsoleCompletion {
    let flow: GameFlowStage = self.server.get_stage();
    let is_loading: bool = self.server.is_loading();
    let levels: Vec<String> = self.list_levels();
    let actions: GameInputActions = self.collect_actions();

    self.console.complete(
      GameConsolePlay {
        source: GameConsoleSource::Drawer,
        settings: &mut self.settings,
        window_input: &mut self.window_input,
        main_times: &self.main_times,
        flow,
        is_loading,
        levels,
        actions,
        saves: self.server.get_saves(),
        hud_visibility: self.flow.get_hud_visibility(),
        frame: None,
        is_development: self.run.get_info().is_development,
      },
      text,
    )
  }

  /// Takes the lines answered since the last call, in entry order.
  pub(crate) fn take_console_lines(&mut self) -> Vec<GameConsoleShown> {
    self.console_flights.take_shown()
  }

  /// Sends `control` to the loop as the player's, returning the latest frame's tick, or `None` when it was refused.
  ///
  /// The loop takes the control after that tick. Refusals are not logged: a replay refuses every control, and a stopped
  /// loop ends play at the next `GameServer::pump`. Nothing is sent while the game opens.
  pub(crate) fn send_player(&self, control: GameControl) -> Option<u64> {
    let simulation: &GameSimulation = self.server.get_simulation()?;

    // Every refusal is reported elsewhere.
    simulation.send_player(control).ok()?;

    Some(simulation.get_latest().map_or(0, |frame| frame.tick))
  }

  /// Ends play after this frame for `reason`; the first reason given is kept.
  pub fn quit(&mut self, reason: GameQuitReason) {
    self.quitting.get_or_insert(reason);
  }

  /// Returns the reason play was asked to end, or `None` while it goes on.
  pub(crate) fn get_quitting(&self) -> Option<GameQuitReason> {
    self.quitting
  }
}
