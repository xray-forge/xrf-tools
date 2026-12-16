use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::time::Instant;

use xrf_error::XrfResult;
use xrf_game_command::{CommandSignature, CommandValues};
use xrf_game_console::{ConsoleAnswer, ConsoleCompletion, ConsoleReply};
use xrf_game_platform::PlatformWindow;
use xrf_game_save::SaveRead;
use xrf_game_server::{
  GameFlowStage, GameLoadAnswer, GameLoadAsk, GameLoadId, GameLoadOutcome, GameSaveAsk, GameSaveDeleteAsk,
  GameSaveRestored, GameServer, GameServerEffect, GameServerNotice, GameSimulation,
};
use xrf_game_settings::GameSettingsStore;
use xrf_game_state::{GameControl, GameLoadSource, GamePauseReason};
use xrf_renderer_contract::RenderCapture;

use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::flight::game_console_flights::GameConsoleFlights;
use crate::console::flight::game_console_request_id::GameConsoleRequestId;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::console::game_console::GameConsole;
use crate::input::game_background::GameBackground;
use crate::input::game_window_input::GameWindowInput;
use crate::load::game_presentation_load::GamePresentationLoad;
use crate::play::game_flow::GameFlow;
use crate::play::game_quit_reason::GameQuitReason;
use crate::play::timing::game_main_times::GameMainTimes;
use crate::render::game_view::GameView;
use crate::save::game_load_flight::GameLoadFlight;
use crate::save::game_save_job::GameSaveJob;
use crate::save::game_saves::GameSaves;
use crate::screenshot::game_screenshot_taker::GameScreenshotTaker;

/// Shared presentation layer state: window and view, run settings, the server and the flow showing it (load, game,
/// control rotation), window input, whether the game is in the background, the main thread's times, the screenshot
/// taker, the console and whether the run is a development one. Play owns it and lends it to each layer in turn, so no
/// layer holds another.
pub struct GameLayerContext<'a> {
  pub window: &'a mut PlatformWindow,
  pub view: &'a GameView,
  /// Run settings, lent to console lines; play applies changes once per frame.
  pub settings: GameSettingsStore,
  /// The game's flow with no window: its loads, its simulation and their notices.
  pub server: GameServer<GamePresentationLoad>,
  /// The server's flow as presentation shows it: the load's view and the game shown.
  pub flow: GameFlow,
  /// Window input state, lent to console lines, read where play takes window events, and noticed by the overlay
  /// while off.
  pub window_input: GameWindowInput,
  /// Whether the game is in the background, followed by play from every window event and told to the renderer and the
  /// running game's mixer on change.
  pub background: GameBackground,
  /// What the main thread's work cost, recorded by play and the overlay's builds, lent to console lines.
  pub main_times: GameMainTimes,
  /// Takes the shots play is asked for: the screenshot writer the game is assembled with, ended with play.
  pub screenshot_taker: Box<dyn GameScreenshotTaker>,
  /// Saves written and loads on their way.
  saves: GameSaves,
  console: GameConsole,
  /// Console lines kept until answered and shown in entry order.
  console_flights: GameConsoleFlights,
  /// Why a layer asked play to end; `None` while it plays on.
  quitting: Option<GameQuitReason>,
  /// Whether the run is a development one, as its command line resolved it, from the menu to its end: the console runs
  /// development commands only then.
  is_development: bool,
}

impl<'a> GameLayerContext<'a> {
  /// Creates the context for `window` and `view` with `settings`, `server`, initial `window_input`, `console` and
  /// `screenshot_taker`, no game shown and nothing timed yet, keeping no saves until given a store (`with_saves`), and
  /// a release run until given the run's level (`with_development`), so a context never given it refuses development
  /// commands.
  pub fn new(
    window: &'a mut PlatformWindow,
    view: &'a GameView,
    settings: GameSettingsStore,
    server: GameServer<GamePresentationLoad>,
    window_input: GameWindowInput,
    console: GameConsole,
    screenshot_taker: Box<dyn GameScreenshotTaker>,
  ) -> Self {
    let background: GameBackground = GameBackground::of_window(window);

    Self {
      window,
      view,
      settings,
      server,
      flow: GameFlow::default(),
      window_input,
      background,
      main_times: GameMainTimes::default(),
      screenshot_taker,
      saves: GameSaves::new(None),
      console,
      console_flights: GameConsoleFlights::default(),
      quitting: None,
      is_development: false,
    }
  }

  /// Times the renderer's start in the view of `launch`, the game the server started at launch, if any.
  pub fn with_launch(mut self, launch: Option<GameLoadId>) -> Self {
    if let Some(load) = launch {
      self.flow.time_renderer(load);
    }

    self
  }

  /// Plays the run as a development one where `is_development`, as its command line resolved it.
  pub fn with_development(mut self, is_development: bool) -> Self {
    self.is_development = is_development;
    self
  }

  /// Returns whether the run is a development one (`--development`), which alone runs development commands.
  pub fn is_development(&self) -> bool {
    self.is_development
  }

  /// Returns the run's saves, which the menu's saves window lists.
  pub(crate) fn get_saves(&self) -> &GameSaves {
    &self.saves
  }

  /// Keeps the run's saves in `saves`.
  pub fn with_saves(mut self, saves: GameSaves) -> Self {
    self.saves = saves;
    self
  }

  /// Runs console line `text` from `source` against settings and the running game, keeping it until answered and
  /// showing lines in entry order; play effects are applied. Agents take the answer by request id
  /// (`take_console_answer`).
  pub fn run_console(&mut self, text: &str, source: GameConsoleSource) -> GameConsoleRequestId {
    self.run_console_by(text, source, |console, play, game| console.execute(play, game, text))
  }

  /// The signature of the console's command `name` by its whole name (`camera pose`), which a call's values are read
  /// against before `run_values`; none for a name no command has.
  pub fn find_signature(&self, name: &str) -> Option<CommandSignature> {
    self.console.find_signature(name)
  }

  /// Runs the command `signature` declares with `values` from `source`, as the bridge calls an exposed command, kept
  /// and shown as the line its values write (`camera pose 1 2 3 free`) and answered as a line is (`run_console`).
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

  /// Runs `execute` on the console against settings and the running game, applying the effects it asks of play, the
  /// server's then presentation's work, and keeping its reply, line `text` from `source`, until answered.
  fn run_console_by(
    &mut self,
    text: &str,
    source: GameConsoleSource,
    execute: impl FnOnce(&mut GameConsole, GameConsolePlay<'_>, Option<GameConsoleGame<'_>>) -> ConsoleReply,
  ) -> GameConsoleRequestId {
    let view: &GameView = self.view;
    let flow: GameFlowStage = self.get_stage();
    let levels: Vec<String> = self.list_levels();
    let reply: ConsoleReply = execute(
      &mut self.console,
      GameConsolePlay {
        settings: &mut self.settings,
        window_input: &mut self.window_input,
        main_times: &self.main_times,
        flow,
        levels,
        is_development: self.is_development,
      },
      self
        .flow
        .get_running_mut()
        .zip(self.server.get_simulation())
        .map(|(running, simulation)| running.lend_console(view, simulation)),
    );

    for effect in self.console.take_server_effects() {
      // A start or a stop lets the view go of the game's level before the server joins its loop.
      if effect.is_stopping() {
        self.hide_game();
      }

      let Some(effect) = self.server.apply(effect) else {
        continue;
      };

      match effect {
        GameServerEffect::Quit => self.quit(GameQuitReason::Console(source)),
        GameServerEffect::JumpToLevel { level } => {
          if let Err(error) = self.flow.jump_to_level(&self.server, &level) {
            log::error!("The game did not move to level '{level}': {error}");
          }
        }
        GameServerEffect::Save(ask) => self.save_game(ask),
        GameServerEffect::Load(GameLoadAsk { name, reply }) => self.saves.read(name, reply),
        GameServerEffect::ListSaves(reply) => self.saves.list(reply, |listing| listing),
        GameServerEffect::DeleteSave(GameSaveDeleteAsk { name, reply }) => self.saves.delete(name, reply),
        // The server's own, applied by it.
        GameServerEffect::Start { .. } | GameServerEffect::Stop => {}
      }
    }

    self.take_notices();

    for work in self.console.take_deferred() {
      work.apply(self);
    }

    self.console_flights.begin(text, reply, source, Instant::now())
  }

  /// Stops any game, then starts `game` from `spawn`; a game that does not open leaves no game, logged.
  fn start_game(&mut self, spawn: &str, game: GameLoadSource) {
    self.hide_game();
    self.server.start_spawn(spawn, game);
    self.take_notices();
  }

  /// Stops the game running or loading, back to no game: the view lets go of its level first, so the renderer reads
  /// nothing more of it, then the server joins its loop and the flow lets go of what showed it.
  pub fn stop_game(&mut self) {
    self.hide_game();
    self.server.stop();
    self.take_notices();
  }

  /// Lets the view go of the level of a game running or loading, before the server stops it; nothing with no game.
  fn hide_game(&self) {
    if self.server.get_stage() != GameFlowStage::Menu {
      self.view.hide();
    }
  }

  /// Advances the flow by a frame: pumps the server, takes its notices and follows the load's view and a level change.
  ///
  /// # Errors
  ///
  /// Returns the server's error (`GameServer::pump`): a game whose failure is fatal did not open, or a loop did not
  /// start or stopped stepping.
  pub(crate) fn advance_flow(&mut self) -> XrfResult<()> {
    self.server.pump()?;
    self.take_notices();
    self.flow.advance(&mut self.server, self.view);

    Ok(())
  }

  /// Takes the server's notices into the flow, a game opened shown with the current settings and background.
  fn take_notices(&mut self) {
    let notices: Vec<GameServerNotice<GamePresentationLoad>> = self.server.take_notices();
    let is_background: bool = self.is_background();

    self
      .flow
      .take_notices(notices, &self.server, self.view, self.settings.get(), is_background);
  }

  /// Returns the flow stage: loading while a load's view shows or the server holds a load, else playing or no game.
  pub fn get_stage(&self) -> GameFlowStage {
    self.flow.get_stage(&self.server)
  }

  /// Returns whether the menu shows: always with no game, over a game played while the menu holds it, never while one
  /// loads.
  pub fn is_menu_open(&self) -> bool {
    match self.get_stage() {
      GameFlowStage::Menu => true,
      GameFlowStage::Loading => false,
      GameFlowStage::Playing => self
        .server
        .get_simulation()
        .is_some_and(|simulation| simulation.get_pace().is_held_by(GamePauseReason::MENU)),
    }
  }

  /// Returns whether the game is in the background, window input as it stands.
  pub(crate) fn is_background(&self) -> bool {
    self.background.is_background(&self.window_input)
  }

  /// Lists the game graph's level names of the running game; empty with none.
  fn list_levels(&self) -> Vec<String> {
    self
      .server
      .get_simulation()
      .map(GameSimulation::list_level_names)
      .unwrap_or_default()
  }

  /// Returns the simulation of the game settled on its level (`GameFlow::is_settled`); `None` otherwise.
  fn get_settled(&self) -> Option<&GameSimulation> {
    self
      .flow
      .is_settled(&self.server)
      .then(|| self.server.get_simulation())
      .flatten()
  }

  /// Saves the running game as `ask` names it, off the loop's thread: the loop copies its state between ticks, the
  /// frame shown becomes the thumbnail, and the save's thread writes. Refused with no store, no game settled on its
  /// level, or a save still being written.
  fn save_game(&mut self, ask: GameSaveAsk) {
    let GameSaveAsk { name, reply } = ask;
    let Some(store) = self.saves.get_store().cloned() else {
      let _ = reply.send(Err(String::from(GameSaves::NO_STORE)));

      return;
    };
    let frame: Receiver<XrfResult<RenderCapture>> = self.view.screenshot();
    let Some(simulation) = self.get_settled() else {
      let _ = reply.send(Err(String::from(
        "a save waits for a game played, with no load running",
      )));

      return;
    };
    let job: GameSaveJob = GameSaveJob {
      snapshot: simulation.snapshot_save(),
      frame,
      context: Arc::clone(simulation.get_save_context()),
      store,
      name,
      asked: Instant::now(),
    };

    self.saves.write(job, reply);
  }

  /// Settles the loads on their way: a save read is put in place of the game settled on its spawn and level, or opened
  /// from its spawn otherwise; a save put in place is taken over by the running game. Each answers its asker once
  /// done. Play calls it once per frame.
  pub(crate) fn settle_saves(&mut self) {
    for flight in self.saves.take_flights() {
      match flight {
        GameLoadFlight::Reading { reply, read } => match read.try_recv() {
          Err(TryRecvError::Empty) => self.saves.keep(GameLoadFlight::Reading { reply, read }),
          Err(TryRecvError::Disconnected) => {
            let _ = reply.send(Err(String::from("the save's read stopped")));
          }
          Ok(Err(reason)) => {
            let _ = reply.send(Err(reason));
          }
          Ok(Ok((name, read))) => self.load_read(name, read, reply),
        },
        GameLoadFlight::Restoring { reply, restored } => match restored.try_recv() {
          Err(TryRecvError::Empty) => self.saves.keep(GameLoadFlight::Restoring { reply, restored }),
          Err(TryRecvError::Disconnected) => {
            self.flow.abandon_restore();

            let _ = reply.send(Err(String::from("the game stopped before the save was loaded")));
          }
          Ok(Err(error)) => {
            self.flow.abandon_restore();

            let _ = reply.send(Err(error.to_string()));
          }
          Ok(Ok(restored)) => {
            if let (Some(running), Some(simulation)) = (self.flow.get_running(), self.server.get_simulation_mut()) {
              running.finish_restore(simulation, &restored);
            }

            let _ = reply.send(Ok(GameLoadOutcome::Loaded(restored.loaded)));
          }
        },
      }
    }
  }

  /// Loads the save shown by `name`, `read` from the store: in place of the game settled on the save's spawn and level,
  /// else as a new session from the save's spawn, which opens on after the answer.
  fn load_read(&mut self, name: String, read: SaveRead, reply: Sender<GameLoadAnswer>) {
    let spawn: String = read.file.header.origin.spawn.clone();
    let level: &str = &read.file.header.origin.level.name;
    // Before the loop can put it in place, so the restore cut the load waits for is this one's.
    let restore_before: u64 = self.flow.get_camera_manager().get_restored_cut();
    let in_place: Option<&GameSimulation> = self
      .get_settled()
      .filter(|simulation| simulation.get_save_context().get_spawn() == spawn && simulation.get_level() == level);

    if let Some(simulation) = in_place {
      let restored: Receiver<XrfResult<GameSaveRestored>> = simulation.restore_saved(name.clone(), read);

      self.flow.begin_restore(&name, restore_before);

      self.saves.keep(GameLoadFlight::Restoring { reply, restored });

      return;
    }

    let opening: GameLoadOutcome = GameLoadOutcome::Opening {
      name: name.clone(),
      backup_reason: read.backup_reason.clone(),
    };

    self.start_game(
      &spawn,
      GameLoadSource::Saved {
        name,
        read: Arc::new(read),
      },
    );

    let _ = reply.send(Ok(opening));
  }

  /// Polls pending console lines: hands over agent answers, readies drawer lines in order, and answers expired ones as
  /// missing. Play calls it once per frame before layer updates.
  pub(crate) fn settle_console(&mut self) {
    self.console_flights.settle(Instant::now());
  }

  /// Takes the answer of agent line `request_id`, once it came.
  pub fn take_console_answer(&mut self, request_id: GameConsoleRequestId) -> Option<ConsoleAnswer> {
    self.console_flights.take_answer(request_id)
  }

  /// Forgets agent line `request_id` (`GameConsoleFlights::forget_answer`).
  pub fn forget_console_answer(&mut self, request_id: GameConsoleRequestId) {
    self.console_flights.forget_answer(request_id);
  }

  /// Completes console line `text` as Tab does: the completed line and choices with hints.
  pub fn complete_console(&mut self, text: &str) -> ConsoleCompletion {
    let flow: GameFlowStage = self.get_stage();
    let levels: Vec<String> = self.list_levels();

    self.console.complete(
      GameConsolePlay {
        settings: &mut self.settings,
        window_input: &mut self.window_input,
        main_times: &self.main_times,
        flow,
        levels,
        is_development: self.is_development,
      },
      text,
    )
  }

  /// Takes lines answered since the last take, in entry order.
  pub(crate) fn take_console_lines(&mut self) -> Vec<GameConsoleShown> {
    self.console_flights.take_shown()
  }

  /// Sends `control` to the loop as the player's (`GameSimulation::send_player`), returning the latest frame's tick once
  /// the loop channel takes it, which bounds the taking tick; `None` when not taken. Refusals are silent, since players
  /// send many per second, replays refuse them all, and a stopped loop ends play at the next `GameServer::pump`.
  /// Nothing is sent while the game opens.
  pub(crate) fn send_player(&self, control: GameControl) -> Option<u64> {
    let simulation: &GameSimulation = self.server.get_simulation()?;

    // Refused only as above, each case shown elsewhere; nothing more to tell.
    simulation.send_player(control).ok()?;

    Some(simulation.get_latest().map_or(0, |frame| frame.tick))
  }

  /// Ends play after the frame for `reason`; the first reason asked stands.
  pub fn quit(&mut self, reason: GameQuitReason) {
    self.quitting.get_or_insert(reason);
  }

  /// Returns why play was asked to end; `None` while it plays on.
  pub(crate) fn get_quitting(&self) -> Option<GameQuitReason> {
    self.quitting
  }
}
