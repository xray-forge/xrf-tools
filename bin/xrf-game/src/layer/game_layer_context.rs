use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::time::Instant;

use xrf_error::XrfResult;
use xrf_game_console::{ConsoleAnswer, ConsoleCompletion, ConsoleReply};
use xrf_game_platform::PlatformWindow;
use xrf_game_save::SaveRead;
use xrf_game_settings::GameSettingsStore;
use xrf_game_state::{GameCommand, GameControl, GameLoadRequest, GameLoadSource, GameWorldCommand};
use xrf_renderer_contract::RenderCapture;

use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::flight::game_console_flights::GameConsoleFlights;
use crate::console::flight::game_console_request_id::GameConsoleRequestId;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::console::game_console::GameConsole;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::devtools::game_panels::GamePanels;
use crate::input::game_background::GameBackground;
use crate::input::game_window_input::GameWindowInput;
use crate::memory::game_memory_watch::GameMemoryWatch;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::render::game_view::GameView;
use crate::run::game_flow::GameFlow;
use crate::run::game_quit_reason::GameQuitReason;
use crate::run::game_running::GameRunning;
use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_load_ask::GameLoadAsk;
use crate::save::game_load_flight::GameLoadFlight;
use crate::save::game_load_outcome::GameLoadOutcome;
use crate::save::game_save_ask::GameSaveAsk;
use crate::save::game_save_delete_ask::GameSaveDeleteAsk;
use crate::save::game_save_job::GameSaveJob;
use crate::save::game_save_restored::GameSaveRestored;
use crate::save::game_saves::GameSaves;
use crate::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::screenshot::file::game_screenshot_time::GameScreenshotTime;
use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;
use crate::screenshot::game_screenshot_job::GameScreenshotJob;
use crate::screenshot::game_screenshot_metadata::GameScreenshotMetadata;
use crate::screenshot::game_screenshot_writer::GameScreenshotWriter;
use crate::timing::game_main_times::GameMainTimes;

/// Shared presentation layer state: window and view, run settings, flow (load, game, control rotation), open panels,
/// window input, whether the game is in the background, process memory, main thread times, the screenshot writer and
/// the console. Play owns it and lends it to each layer in turn, so no layer holds another.
pub(crate) struct GameLayerContext<'a> {
  pub window: &'a mut PlatformWindow,
  pub view: &'a GameView,
  /// Run settings, lent to console lines; play applies changes once per frame.
  pub settings: GameSettingsStore,
  /// Running load and played game.
  pub flow: GameFlow,
  /// Open developer panels, lent to console lines and drawn by the overlay.
  pub panels: GamePanels,
  /// Window input state, lent to console lines, read where play takes window events, and noticed by the overlay
  /// while off.
  pub window_input: GameWindowInput,
  /// Whether the game is in the background, followed by play from every window event and told to the renderer and the
  /// running game's mixer on change.
  pub background: GameBackground,
  /// Process memory, read at most once a second by the developer build and lent to panels and control reads.
  pub memory: GameMemoryWatch,
  /// Main thread iteration and developer build costs, recorded by play and the layer, lent to console lines and read by
  /// readouts, panels and control reads.
  pub main_times: GameMainTimes,
  /// Screenshot writer thread for console and bridge shots, ended with play.
  screenshots: GameScreenshotWriter,
  /// Saves written and loads on their way.
  saves: GameSaves,
  console: GameConsole,
  /// Console lines kept until answered and shown in entry order.
  console_flights: GameConsoleFlights,
  /// Why a layer asked play to end; `None` while it plays on.
  quitting: Option<GameQuitReason>,
}

impl<'a> GameLayerContext<'a> {
  /// Creates the context for `window` and `view` with `settings`, `flow`, initial `window_input`, `console` and
  /// `screenshots`, keeping no saves until given a store (`with_saves`).
  pub(crate) fn new(
    window: &'a mut PlatformWindow,
    view: &'a GameView,
    settings: GameSettingsStore,
    flow: GameFlow,
    window_input: GameWindowInput,
    console: GameConsole,
    screenshots: GameScreenshotWriter,
  ) -> Self {
    let background: GameBackground = GameBackground::of_window(window);

    Self {
      window,
      view,
      settings,
      flow,
      panels: GamePanels::default(),
      window_input,
      background,
      memory: GameMemoryWatch::default(),
      main_times: GameMainTimes::default(),
      screenshots,
      saves: GameSaves::new(None),
      console,
      console_flights: GameConsoleFlights::default(),
      quitting: None,
    }
  }

  /// Returns the run's saves, which the menu's saves window lists.
  pub(crate) fn get_saves(&self) -> &GameSaves {
    &self.saves
  }

  /// Keeps the run's saves in `saves`.
  pub(crate) fn with_saves(mut self, saves: GameSaves) -> Self {
    self.saves = saves;
    self
  }

  /// Runs console line `text` from `source` against settings and the running game, keeping it until answered and
  /// showing lines in entry order; play effects are applied. Agents take the answer by request id
  /// (`take_console_answer`).
  pub(crate) fn run_console(&mut self, text: &str, source: GameConsoleSource) -> GameConsoleRequestId {
    let view: &GameView = self.view;
    let reply: ConsoleReply = self.console.execute(
      GameConsolePlay {
        settings: &mut self.settings,
        panels: &mut self.panels,
        window_input: &mut self.window_input,
        main_times: &self.main_times,
        flow: self.flow.get_stage(),
        levels: self.flow.list_levels(),
      },
      self.flow.get_running_mut().map(|running| running.lend_console(view)),
      text,
    );

    for effect in self.console.take_effects() {
      match effect {
        GameConsoleEffect::Quit => self.quit(GameQuitReason::Console(source)),
        GameConsoleEffect::Start { spawn, game } => self.start_game(&spawn, game),
        GameConsoleEffect::Stop => {
          self.flow.stop(view);
        }
        GameConsoleEffect::JumpToLevel { level } => {
          if let Err(error) = self.flow.jump_to_level(&level) {
            log::error!("The game did not move to level '{level}': {error}");
          }
        }
        GameConsoleEffect::Screenshot(ask) => self.take_screenshot(ask),
        GameConsoleEffect::Save(ask) => self.save_game(ask),
        GameConsoleEffect::Load(GameLoadAsk { name, reply }) => self.saves.read(name, reply),
        GameConsoleEffect::ListSaves(reply) => self.saves.list(false, reply),
        GameConsoleEffect::DeleteSave(GameSaveDeleteAsk { name, reply }) => self.saves.delete(name, reply),
      }
    }

    self.console_flights.begin(text, reply, source, Instant::now())
  }

  /// Stops any game, then starts `game` from `spawn`; a game that does not open leaves no game, logged.
  fn start_game(&mut self, spawn: &str, game: GameLoadSource) {
    self.flow.stop(self.view);

    let request: GameLoadRequest = self.flow.create_request(spawn, game);

    if let Err(error) = self.flow.start(request, false, false) {
      log::error!("The game from spawn '{spawn}' did not start: {error}");
    }
  }

  /// Takes the `ask` screenshot of the current view, answered once the writer saves it or at once with why not. The
  /// renderer provides the frame (`GameView::screenshot` for clean, the presented frame with tools) and the writer
  /// saves it, so the main thread never waits; nothing reaches the loop.
  pub(crate) fn take_screenshot(&self, ask: GameScreenshotAsk) {
    let GameScreenshotAsk { kind, place, reply } = ask;

    // Refused before the renderer is asked, so a burst past the writer's room draws nothing more.
    if let Some(reason) = self.screenshots.check_room() {
      return GameScreenshotWriter::refuse(&reply, reason);
    }

    let asked: Instant = Instant::now();
    let metadata: GameScreenshotMetadata = GameScreenshotMetadata::of(
      &GamePresentationStatus::read(self, asked),
      self.view.get_frame_report().as_deref(),
      kind,
    );
    let frame: Receiver<XrfResult<RenderCapture>> = if kind.is_tools() {
      self.view.capture()
    } else {
      self.view.screenshot()
    };

    self.screenshots.write(GameScreenshotJob {
      frame,
      name: GameScreenshotName {
        place,
        time: GameScreenshotTime::read_local(),
        level: metadata.level.clone(),
      },
      metadata,
      asked,
      reply,
    });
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
    let Some(running) = self.flow.get_settled_mut() else {
      let _ = reply.send(Err(String::from(
        "a save waits for a game played, with no load running",
      )));

      return;
    };
    let job: GameSaveJob = GameSaveJob {
      snapshot: running.snapshot_save(),
      frame,
      context: Arc::clone(running.get_save_context()),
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
            if let Some(running) = self.flow.get_running_mut() {
              running.finish_restore(&restored);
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
    let in_place: Option<&mut GameRunning> = self
      .flow
      .get_settled_mut()
      .filter(|running| running.get_save_context().get_spawn() == spawn && running.get_level() == level);

    if let Some(running) = in_place {
      let restored: Receiver<XrfResult<GameSaveRestored>> = running.restore_saved(name.clone(), read);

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
  pub(crate) fn take_console_answer(&mut self, request_id: GameConsoleRequestId) -> Option<ConsoleAnswer> {
    self.console_flights.take_answer(request_id)
  }

  /// Forgets agent line `request_id` (`GameConsoleFlights::forget_answer`).
  pub(crate) fn forget_console_answer(&mut self, request_id: GameConsoleRequestId) {
    self.console_flights.forget_answer(request_id);
  }

  /// Completes console line `text` as Tab does: the completed line and choices with hints.
  pub(crate) fn complete_console(&mut self, text: &str) -> ConsoleCompletion {
    self.console.complete(
      GameConsolePlay {
        settings: &mut self.settings,
        panels: &mut self.panels,
        window_input: &mut self.window_input,
        main_times: &self.main_times,
        flow: self.flow.get_stage(),
        levels: self.flow.list_levels(),
      },
      text,
    )
  }

  /// Takes lines answered since the last take, in entry order.
  pub(crate) fn take_console_lines(&mut self) -> Vec<GameConsoleShown> {
    self.console_flights.take_shown()
  }

  /// Sends `control` to the loop as the player's (`GameRunning::send_player`), returning the latest frame's tick once
  /// the loop channel takes it, which bounds the taking tick; `None` when not taken. Refusals are silent, as
  /// [`Self::send_world`]'s.
  pub(crate) fn send_player(&self, control: GameControl) -> Option<u64> {
    let running: &GameRunning = self.flow.get_running()?;

    // Refused only as `send_world` says, each case shown elsewhere; nothing more to tell.
    running.send_player(control).ok()?;

    Some(running.get_latest().map_or(0, |frame| frame.tick))
  }

  /// Sends a world `command` a key asks, such as the noclip toggle, to the loop, returning the latest frame's tick once
  /// the loop channel takes it; `None` when not taken. Refusals are silent, since players send many per second, replays
  /// refuse them all, and a stopped loop ends play at the next `GameRunning::check`. Nothing is sent while the game
  /// opens.
  pub(crate) fn send_world(&self, command: GameWorldCommand) -> Option<u64> {
    let running: &GameRunning = self.flow.get_running()?;

    // Refused only as above, each case shown elsewhere; nothing more to tell.
    running.send(GameCommand::World(command)).ok()?;

    Some(running.get_latest().map_or(0, |frame| frame.tick))
  }

  /// Ends play after the frame for `reason`; the first reason asked stands.
  pub(crate) fn quit(&mut self, reason: GameQuitReason) {
    self.quitting.get_or_insert(reason);
  }

  /// Returns why play was asked to end; `None` while it plays on.
  pub(crate) fn get_quitting(&self) -> Option<GameQuitReason> {
    self.quitting
  }
}
