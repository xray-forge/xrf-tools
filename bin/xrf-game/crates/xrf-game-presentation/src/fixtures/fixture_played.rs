use std::any::Any;
use std::marker::PhantomData;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use xrf_game_command::CommandValues;
use xrf_game_console::{ConsoleAnswer, ConsoleCompletion, ConsoleReply};
use xrf_game_loop::LoopSession;
use xrf_game_save::SaveName;
use xrf_game_server::fixtures::fixture_server::GameServerFixture;
use xrf_game_server::{
  GameLoadAsk, GameLoadOutcome, GameSaveAsk, GameSaveDeleteAsk, GameSaveLoaded, GameSaveWritten, GameServerEffect,
};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_game_state::{GameSaveProof, GameState};

use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::game_console::GameConsole;
use crate::console::game_console_deferred::GameConsoleDeferred;
use crate::fixtures::fixture_presentation::StubView;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::play::game_flow_stage::GameFlowStage;
use crate::render::game_frame_times::GameFrameTimes;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::screenshot::game_screenshot_place::GameScreenshotPlace;
use crate::view::game_camera_manager::GameCameraManager;
use crate::weather::game_weather::GameWeather;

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

/// Console and settings store lent per line, as play holds them, plus the server's game and the weather when a game
/// runs, in a development run unless `is_release`, assembled by `A`.
pub struct GamePlayedFixture<A: GamePlayedAssembly> {
  pub store: GameSettingsStore,
  pub console: GameConsole,
  pub server: GameServerFixture,
  pub weather: GameWeather,
  pub frame_times: Mutex<GameFrameTimes>,
  pub window_input: GameWindowInput,
  pub extensions: GameExtensions,
  pub camera_manager: Arc<GameCameraManager>,
  pub is_release: bool,
  pub assembly: PhantomData<A>,
}

impl<A: GamePlayedAssembly> GamePlayedFixture<A> {
  /// Creates a store over `settings` saving to `files`, and the console with no game running.
  pub fn new(settings: GameSettings, files: Vec<PathBuf>) -> Self {
    Self {
      store: GameSettingsStore::new(settings, files),
      console: A::create_console(),
      server: GameServerFixture::default(),
      weather: GameWeather::default(),
      frame_times: Mutex::new(GameFrameTimes::default()),
      window_input: GameWindowInput::default(),
      extensions: A::create_extensions(),
      camera_manager: Arc::new(GameCameraManager::default()),
      is_release: false,
      assembly: PhantomData,
    }
  }

  /// Creates the console over the test field stepped by a loop in `session`.
  pub fn running(session: LoopSession<GameState>) -> Self {
    Self {
      server: GameServerFixture::running(session),
      ..Self::new(GameSettings::default(), Vec::new())
    }
  }

  /// Returns the flow stage: a game played, or the menu with none.
  fn get_flow(&self) -> GameFlowStage {
    if self.server.is_played() {
      GameFlowStage::Playing
    } else {
      GameFlowStage::Menu
    }
  }

  /// Runs `run` on the console with the store, window input and extensions lent, and the game when one runs.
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
    for effect in self.console.take_server_effects() {
      match effect {
        GameServerEffect::Quit
        | GameServerEffect::Start { .. }
        | GameServerEffect::Stop
        | GameServerEffect::JumpToLevel { .. } => {}
        GameServerEffect::Save(GameSaveAsk { name, reply }) => {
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
        }
        GameServerEffect::ListSaves(reply) => {
          reply.send(Ok(Vec::new())).expect("the line awaits it");
        }
        GameServerEffect::DeleteSave(GameSaveDeleteAsk { name, reply }) => {
          reply.send(Ok(name.to_string())).expect("the line awaits it");
        }
        GameServerEffect::Load(GameLoadAsk { name, reply }) => {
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
        }
      }
    }

    self
      .console
      .take_deferred()
      .into_iter()
      .map(|work: Box<dyn GameConsoleDeferred>| {
        let any: Box<dyn Any> = work;
        let GameScreenshotAsk { kind, place, reply } = *any.downcast::<GameScreenshotAsk>().expect("a screenshot");

        reply.send(answer(kind)).expect("the line awaits it");

        GameScreenshotAskedFixture { kind, place }
      })
      .collect()
  }
}
