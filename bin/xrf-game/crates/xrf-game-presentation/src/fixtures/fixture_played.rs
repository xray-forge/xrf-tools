use std::any::Any;
use std::marker::PhantomData;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xrf_game_command::CommandValues;
use xrf_game_console::{ConsoleAnswer, ConsoleCompletion, ConsoleReply};
use xrf_game_loop::{GameLoop, LoopClock, LoopPace, LoopSession, LoopStepper};
use xrf_game_save::SaveName;
use xrf_game_server::{GameAlifeHistory, GameServerGame, GameServerLine};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_game_state::fixtures::fixture_states::state;
use xrf_game_state::{GameCommand, GameSaveProof, GameState};
use xrf_logging::{LogFilter, LogLevels};

use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::game_console::GameConsole;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_state::GameConsoleState;
use crate::fixtures::fixture_presentation::StubView;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::play::game_flow_stage::GameFlowStage;
use crate::render::game_frame_times::GameFrameTimes;
use crate::save::game_load_ask::GameLoadAsk;
use crate::save::game_load_outcome::GameLoadOutcome;
use crate::save::game_save_ask::GameSaveAsk;
use crate::save::game_save_delete_ask::GameSaveDeleteAsk;
use crate::save::game_save_loaded::GameSaveLoaded;
use crate::save::game_save_written::GameSaveWritten;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::screenshot::game_screenshot_place::GameScreenshotPlace;
use crate::view::game_camera_manager::GameCameraManager;
use crate::weather::game_weather::GameWeather;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
pub const WAIT: Duration = Duration::from_secs(5);

/// What a played console is assembled from: its commands and the extensions lent to each line, presentation's alone
/// or with what an assembly adds, the tools' among them.
pub trait GamePlayedAssembly {
  /// Creates the console the lines run in.
  fn create_console() -> GameConsole;

  /// Creates the extensions lent to each line.
  fn create_extensions() -> GameExtensions;
}

/// Screenshot a console line asked of play: kind and filing place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GameScreenshotAskedFixture {
  /// Picture content.
  pub kind: GameScreenshotKind,
  /// Filing place.
  pub place: GameScreenshotPlace,
}

/// Console and settings store lent per line, as play holds them, plus the game loop and weather when a game runs, in a
/// development run unless `is_release`, assembled by `A`.
pub struct GamePlayedFixture<A: GamePlayedAssembly> {
  pub store: GameSettingsStore,
  pub console: GameConsole,
  pub game: Option<GameLoop<GameState>>,
  pub weather: GameWeather,
  pub frame_times: Mutex<GameFrameTimes>,
  pub window_input: GameWindowInput,
  pub extensions: GameExtensions,
  pub camera_manager: Arc<GameCameraManager>,
  pub alife_history: GameAlifeHistory,
  pub is_release: bool,
  pub assembly: PhantomData<A>,
}

impl<A: GamePlayedAssembly> GamePlayedFixture<A> {
  /// Creates a store over `settings` saving to `files`, and the console with no game running.
  pub fn new(settings: GameSettings, files: Vec<PathBuf>) -> Self {
    Self {
      store: GameSettingsStore::new(settings, files),
      console: A::create_console(),
      game: None,
      weather: GameWeather::default(),
      frame_times: Mutex::new(GameFrameTimes::default()),
      window_input: GameWindowInput::default(),
      extensions: A::create_extensions(),
      camera_manager: Arc::new(GameCameraManager::default()),
      alife_history: GameAlifeHistory::default(),
      is_release: false,
      assembly: PhantomData,
    }
  }

  /// Creates the console over the test field stepped by a loop in `session`.
  pub fn running(session: LoopSession<GameState>) -> Self {
    let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
    let game: GameLoop<GameState> =
      GameLoop::start(LoopStepper::new(clock.get_step(), state()), clock, session).expect("the loop starts");

    Self {
      game: Some(game),
      ..Self::new(GameSettings::default(), Vec::new())
    }
  }

  /// Returns the flow stage: a game played, or the menu with none.
  fn get_flow(&self) -> GameFlowStage {
    if self.game.is_some() {
      GameFlowStage::Playing
    } else {
      GameFlowStage::Menu
    }
  }

  /// Returns the test graph's levels while a game runs, as play lends them.
  fn list_levels(&self) -> Vec<String> {
    if self.game.is_some() {
      vec![String::from("zaton"), String::from("jupiter")]
    } else {
      Vec::new()
    }
  }

  /// Runs `run` on the console with the store, window input and extensions lent, and the game when one runs.
  fn lend<R>(
    &mut self,
    run: impl for<'a> FnOnce(&'a mut GameConsole, GameConsolePlay<'a>, Option<GameConsoleGame<'a>>) -> R,
  ) -> R {
    let flow: GameFlowStage = self.get_flow();
    let levels: Vec<String> = self.list_levels();
    let game: Option<GameConsoleGame<'_>> = self.game.as_ref().map(|game_loop| GameConsoleGame {
      server: GameServerGame {
        game_loop,
        alife_history: &self.alife_history,
      },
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
        settings: &mut self.store,
        window_input: &mut self.window_input,
        extensions: &mut self.extensions,
        flow,
        levels,
        is_development: !self.is_release,
      },
      game,
    )
  }

  /// Runs `line` with the store and game lent, returning its reply.
  pub fn ask(&mut self, line: &str) -> ConsoleReply {
    self.lend(|console, play, game| console.execute(play, game, line))
  }

  /// Runs command `name` with `values` as the bridge calls an exposed command, with the store and game lent.
  pub fn ask_values(&mut self, name: &str, values: &CommandValues) -> ConsoleReply {
    self.lend(|console, play, game| console.execute_values(play, game, name, values))
  }

  /// Completes `line` as Tab does in the drawer.
  pub fn complete(&mut self, line: &str) -> ConsoleCompletion {
    self.lend(|console, play, _| console.complete(play, line))
  }

  /// Runs `line`, which answers at once.
  pub fn run(&mut self, line: &str) -> ConsoleAnswer {
    match self.ask(line) {
      ConsoleReply::Now(answer) => answer,
      ConsoleReply::Later(_) => panic!("'{line}' answered later"),
    }
  }

  /// Answers every screenshot asked since the last call with `answer`, as the writer would, every save as written,
  /// every load as loaded, every listing as empty and every deletion as done, and returns the screenshot kinds and
  /// places asked.
  pub fn answer_asks(
    &mut self,
    answer: impl Fn(GameScreenshotKind) -> GameScreenshotAnswer,
  ) -> Vec<GameScreenshotAskedFixture> {
    self
      .console
      .take_effects()
      .into_iter()
      .filter_map(|effect| match effect {
        GameConsoleEffect::Deferred(work) => {
          let any: Box<dyn Any> = work;
          let GameScreenshotAsk { kind, place, reply } = *any.downcast::<GameScreenshotAsk>().expect("a screenshot");

          reply.send(answer(kind)).expect("the line awaits it");

          Some(GameScreenshotAskedFixture { kind, place })
        }
        GameConsoleEffect::Quit
        | GameConsoleEffect::Start { .. }
        | GameConsoleEffect::Stop
        | GameConsoleEffect::JumpToLevel { .. } => None,
        GameConsoleEffect::Save(GameSaveAsk { name, reply }) => {
          let name: SaveName = name.unwrap_or_else(|| SaveName::quick(1));

          reply
            .send(Ok(GameSaveWritten {
              path: PathBuf::from(name.as_str()),
              name,
              bytes: 0,
              raw_bytes: 0,
              tick: 0,
              elapsed: Duration::ZERO,
            }))
            .expect("the line awaits it");

          None
        }
        GameConsoleEffect::ListSaves(reply) => {
          reply.send(Ok(Vec::new())).expect("the line awaits it");

          None
        }
        GameConsoleEffect::DeleteSave(GameSaveDeleteAsk { name, reply }) => {
          reply.send(Ok(name.to_string())).expect("the line awaits it");

          None
        }
        GameConsoleEffect::Load(GameLoadAsk { name, reply }) => {
          let name: SaveName = name.unwrap_or_else(|| SaveName::quick(1));

          reply
            .send(Ok(GameLoadOutcome::Loaded(GameSaveLoaded {
              name: name.to_string(),
              tick: 0,
              differences: Vec::new(),
              notes: Vec::new(),
              proof: GameSaveProof::Proven,
              backup_reason: None,
            })))
            .expect("the line awaits it");

          None
        }
      })
      .collect()
  }

  /// Sends `command` to the running game as a console line does, answering `done` once taken.
  pub fn send(&mut self, command: GameCommand, done: &str) -> ConsoleReply {
    let mut effects: Vec<GameConsoleEffect> = Vec::new();
    let flow: GameFlowStage = self.get_flow();
    let levels: Vec<String> = self.list_levels();
    let log_levels: LogLevels = LogLevels::new(LogFilter::without_directives());
    let state: GameConsoleState<'_> = GameConsoleState {
      server: GameServerLine::new(
        self.game.as_ref().map(|game_loop| GameServerGame {
          game_loop,
          alife_history: &self.alife_history,
        }),
        !self.is_release,
        &log_levels,
      ),
      settings: &mut self.store,
      window_input: &mut self.window_input,
      extensions: &mut self.extensions,
      flow,
      levels,
      effects: &mut effects,
      game: self.game.as_ref().map(|game_loop| GameConsoleGame {
        server: GameServerGame {
          game_loop,
          alife_history: &self.alife_history,
        },
        weather: GameConsoleWeather {
          weather: &mut self.weather,
          view: &StubView,
        },
        music: GameConsoleMusic { view: &StubView },
        frame_times: &self.frame_times,
        camera_manager: &self.camera_manager,
      }),
    };

    state.server.send(command, done)
  }

  /// Returns the running loop.
  fn get_loop(&self) -> &GameLoop<GameState> {
    self.game.as_ref().expect("a game runs")
  }

  /// Reads the running loop tick between two ticks.
  pub fn read_tick(&self) -> u64 {
    self
      .get_loop()
      .snapshot(|stepper| stepper.get_time().tick)
      .recv_timeout(WAIT)
      .expect("the loop answers")
  }

  /// Returns the published pace of the running loop.
  pub fn read_pace(&self) -> LoopPace {
    self.get_loop().get_snapshots().get_pace()
  }

  /// Waits until the running loop stands still and returns its tick.
  pub fn wait_still(&self) -> u64 {
    let deadline: Instant = Instant::now() + WAIT;

    loop {
      if let LoopPace::Paused { tick, .. } = self.read_pace() {
        return tick;
      }

      assert!(Instant::now() < deadline, "the loop never stood still");
      std::thread::sleep(Duration::from_millis(1));
    }
  }

  /// Waits until the running loop publishes its first frame, which the actor view reads.
  pub fn wait_frame(&self) {
    let deadline: Instant = Instant::now() + WAIT;

    while self.get_loop().get_snapshots().get_latest().is_none() {
      assert!(Instant::now() < deadline, "the loop never published a frame");
      std::thread::sleep(Duration::from_millis(1));
    }
  }
}
