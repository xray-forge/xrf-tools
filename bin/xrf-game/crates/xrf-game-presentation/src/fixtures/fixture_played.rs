use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use xrf_game_command::CommandValues;
use xrf_game_console::{ConsoleAnswer, ConsoleCompletion, ConsoleReply};
use xrf_game_loop::LoopSession;
use xrf_game_server::fixtures::fixture_server::{GameServerFixture, WAIT, write_save};
use xrf_game_server::{GameFlowStage, GameServerSaves};
use xrf_game_settings::{GameLoadedSettings, GamePreset, GameSettings, GameSettingsStore};
use xrf_game_state::GameState;

use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_presentation::StubView;
use crate::hud::game_hud_visibility::GameHudVisibility;
use crate::input::game_input_actions::GameInputActions;
use crate::input::game_window_input::GameWindowInput;
use crate::play::timing::game_main_times::GameMainTimes;
use crate::render::game_frame_times::GameFrameTimes;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::screenshot::game_screenshot_place::GameScreenshotPlace;
use crate::screenshot::game_screenshot_request::GameScreenshotRequest;
use crate::view::game_camera_manager::GameCameraManager;
use crate::weather::game_weather::GameWeather;

/// Assembly of a played console: presentation's commands alone, or with the tools' commands and state, which a test can
/// read.
pub trait GamePlayedAssembly: Default {
  /// Creates the console that runs the lines.
  fn create_console(&self) -> GameConsole;
}

/// Screenshot a console line requested from play.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GameScreenshotAskedFixture {
  /// Content of the picture.
  pub kind: GameScreenshotKind,
  /// Location the file is saved to.
  pub place: GameScreenshotPlace,
}

/// Console with everything play lends each line, assembled by `assembly`.
///
/// It lends the settings, window input, main thread times and saves, and the server's game with its weather when one
/// runs. The run is a development one unless `is_release`, and its saves have their own directory.
pub struct GamePlayedFixture<A: GamePlayedAssembly> {
  pub store: GameSettingsStore,
  pub console: GameConsole,
  pub server: GameServerFixture,
  pub weather: GameWeather,
  pub frame_times: Mutex<GameFrameTimes>,
  pub window_input: GameWindowInput,
  pub hud_visibility: Arc<GameHudVisibility>,
  pub main_times: GameMainTimes,
  pub camera_manager: Arc<GameCameraManager>,
  /// Source of the lines run.
  pub source: GameConsoleSource,
  pub is_release: bool,
  /// Actions that keys may be bound to.
  pub(crate) actions: GameInputActions,
  pub assembly: A,
}

impl<A: GamePlayedAssembly> GamePlayedFixture<A> {
  /// Creates a store over `settings` that saves to `files`, and the console with no game running.
  pub fn new(settings: GameSettings, files: Vec<PathBuf>) -> Self {
    let assembly: A = A::default();

    Self {
      store: GameSettingsStore::new(
        GameLoadedSettings {
          preset: GamePreset::default(),
          settings,
        },
        files,
      ),
      console: assembly.create_console(),
      server: Self::keep_saves(GameServerFixture::default()),
      weather: GameWeather::default(),
      frame_times: Mutex::new(GameFrameTimes::default()),
      window_input: GameWindowInput::default(),
      hud_visibility: Arc::default(),
      main_times: GameMainTimes::default(),
      camera_manager: Arc::new(GameCameraManager::default()),
      source: GameConsoleSource::Drawer,
      is_release: false,
      actions: GameInputActions::default(),
      assembly,
    }
  }

  /// Creates the console over the test field, stepped by a loop in `session`.
  pub fn running(session: LoopSession<GameState>) -> Self {
    Self {
      server: Self::keep_saves(GameServerFixture::running(session)),
      ..Self::new(GameSettings::default(), Vec::new())
    }
  }

  /// Creates the console over the game `state`, stepped by a loop.
  pub fn over(state: GameState) -> Self {
    Self {
      server: Self::keep_saves(GameServerFixture::over(state, LoopSession::default())),
      ..Self::new(GameSettings::default(), Vec::new())
    }
  }

  /// Gives `server`'s saves a numbered directory, so tests running at once never share saves.
  fn keep_saves(server: GameServerFixture) -> GameServerFixture {
    static FIXTURES: AtomicUsize = AtomicUsize::new(0);

    server.with_saves(&format!("played-{}", FIXTURES.fetch_add(1, Ordering::Relaxed)))
  }

  /// Returns the run's saves.
  fn get_saves(&self) -> &GameServerSaves {
    self.server.saves.as_ref().expect("a played fixture keeps saves")
  }

  /// Writes the save `name` into the run's saves, as the server fixtures' `write_save` does, and returns its file.
  pub fn write_save(&self, name: &str) -> PathBuf {
    write_save(self.get_saves().get_store().get_directory(), name, 1)
  }

  /// Returns the flow stage: playing, or the menu with no game.
  fn get_flow(&self) -> GameFlowStage {
    if self.server.is_played() {
      GameFlowStage::Playing
    } else {
      GameFlowStage::Menu
    }
  }

  /// Runs `run` on the console with play's state, and the game when one runs.
  fn lend<R>(
    &mut self,
    run: impl for<'a> FnOnce(&'a mut GameConsole, GameConsolePlay<'a>, Option<GameConsoleGame<'a>>) -> R,
  ) -> R {
    let flow: GameFlowStage = self.get_flow();
    let levels: Vec<String> = self.server.list_levels();
    let game: Option<GameConsoleGame<'_>> = self.server.lend_game().map(|server| GameConsoleGame {
      server,
      weather: GameConsoleWeather {
        weather: &mut self.weather,
        view: &StubView,
      },
      music: GameConsoleMusic { view: &StubView },
      frame_times: &self.frame_times,
      camera_manager: &self.camera_manager,
    });

    run(
      &mut self.console,
      GameConsolePlay {
        source: self.source,
        settings: &mut self.store,
        window_input: &mut self.window_input,
        hud_visibility: Arc::clone(&self.hud_visibility),
        main_times: &self.main_times,
        flow,
        is_loading: false,
        levels,
        actions: self.actions.clone(),
        saves: self.server.saves.as_ref(),
        frame: None,
        is_development: !self.is_release,
      },
      game,
    )
  }

  /// Runs `line` and returns its reply.
  pub fn ask(&mut self, line: &str) -> ConsoleReply {
    self.lend(|console, play, game| console.execute(play, game, line))
  }

  /// Runs command `name` with `values`, as the bridge calls an exposed command.
  pub fn ask_values(&mut self, name: &str, values: &CommandValues) -> ConsoleReply {
    self.lend(|console, play, game| console.execute_values(play, game, name, values))
  }

  /// Completes `line` as Tab does in the drawer.
  pub fn complete(&mut self, line: &str) -> ConsoleCompletion {
    self.lend(|console, play, _| console.complete(play, line))
  }

  /// Runs `line`, which must answer at once.
  pub fn run(&mut self, line: &str) -> ConsoleAnswer {
    match self.ask(line) {
      ConsoleReply::Now(answer) => answer,
      ConsoleReply::Later(_) => panic!("'{line}' answered later"),
    }
  }

  /// Answers every screenshot requested since the last call with `answer`, and returns the requests.
  pub fn answer_requests(
    &mut self,
    answer: impl Fn(GameScreenshotKind) -> GameScreenshotAnswer,
  ) -> Vec<GameScreenshotAskedFixture> {
    self
      .console
      .take_screenshots()
      .into_iter()
      .map(|GameScreenshotRequest { kind, place, reply }| {
        reply.send(answer(kind)).expect("the line awaits it");

        GameScreenshotAskedFixture { kind, place }
      })
      .collect()
  }

  /// Polls `reply` until it is answered, answering each load whose save was read (`GameServerFixture::answer_loads`).
  ///
  /// It fails after the server fixtures' [`WAIT`].
  pub fn wait_line(&self, reply: &mut ConsoleReply) -> ConsoleAnswer {
    let deadline: Instant = Instant::now() + WAIT;

    loop {
      self.server.answer_loads();

      if let Some(answer) = reply.try_answer(Instant::now()) {
        return answer.clone();
      }

      assert!(Instant::now() < deadline, "the reply never came");
      thread::sleep(Duration::from_millis(1));
    }
  }
}
