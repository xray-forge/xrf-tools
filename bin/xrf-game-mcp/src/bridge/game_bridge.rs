use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use log::LevelFilter;
use serde_json::Value;
use xrf_directories::DataDirectories;
use xrf_error::XrfError;
use xrf_game_wire::{
  GameAttach, GameDescription, GameDescriptionDigest, GameEvent, GameLaunch, GameLaunchWindowInput, GameRequest,
  GameRequestKind, GameResponse,
};

use crate::bridge::game_attached::GameAttached;
use crate::bridge::game_bridge_build::GameBridgeBuild;
use crate::bridge::game_child::GameChild;
use crate::bridge::game_described::GameDescribed;
use crate::bridge::game_exit::GameExit;
use crate::bridge::game_failure::GameFailure;
use crate::bridge::game_gone::GameGone;
use crate::bridge::game_headless_child::GameHeadlessChild;
use crate::bridge::game_help_child::GameHelpChild;
use crate::bridge::game_link::GameLink;
use crate::bridge::game_process::GameProcess;
use crate::bridge::log::game_log_mark::GameLogMark;
use crate::bridge::log::game_log_query::GameLogQuery;
use crate::bridge::log::game_logs::GameLogs;

/// Backend of the bridge's tools: starts or attaches to a game, sends it requests and reads game logs from disk.
///
/// It keeps the description and run level its tools are listed from: the built game's (`help --json`) at first, then
/// those of the last driven game, taken from its `ready` event or attach file and a `describe` request.
pub struct GameBridge {
  /// Game executable started as the bridge's child.
  executable: PathBuf,
  /// Game logs on disk.
  logs: GameLogs,
  /// Candidate attach file locations written by a listening game, best first.
  attach_files: Vec<PathBuf>,
  /// Driven game, if any.
  game: Option<GameLink>,
  /// Running bridge build compared with the one built beside it; `None` when unknown.
  build: Option<GameBridgeBuild>,
  /// Description the tools are listed from; `None` until a game describes itself.
  described: Option<GameDescribed>,
  /// Whether the tools are listed for a development run: the level of the last driven game, true before any.
  is_development: bool,
}

impl GameBridge {
  /// Start timeout for the game to stand ready; a first run compiles the renderer's shaders.
  const READY_WAIT: Duration = Duration::from_secs(300);

  /// Time a game with closed output gets to exit before it counts as hung; a panicking game first writes its log.
  const EXIT_WAIT: Duration = Duration::from_secs(5);

  /// Log lines about the replay quoted in a verify answer; the verdict is the last.
  const VERDICT_LINES: usize = 12;

  /// Creates a bridge over game `executable`, its `logs`, and candidate `attach_files`.
  pub fn new(executable: PathBuf, logs: GameLogs, attach_files: Vec<PathBuf>) -> Self {
    Self {
      executable,
      logs,
      attach_files,
      game: None,
      build: None,
      described: None,
      is_development: true,
    }
  }

  /// Returns the bridge with its tools listed from `description`.
  #[must_use]
  pub fn with_description(mut self, description: Option<GameDescription>) -> Self {
    self.described = description.map(GameDescribed::new);

    self
  }

  /// Returns the description the tools are listed from; `None` until a game describes itself.
  pub fn get_described(&self) -> Option<&GameDescribed> {
    self.described.as_ref()
  }

  /// Returns whether the tools are listed for a development run, which offers every described command.
  ///
  /// The level is the last driven game's, and development before any.
  pub fn is_development(&self) -> bool {
    self.is_development
  }

  /// Returns the run level's word in an answer: `development` or `release`.
  fn name_level(is_development: bool) -> &'static str {
    match is_development {
      true => "development",
      false => "release",
    }
  }

  /// Returns the bridge with `build`, so start and attach report a newer bridge build.
  #[must_use]
  pub fn with_build(mut self, build: Option<GameBridgeBuild>) -> Self {
    self.build = build;

    self
  }

  /// Creates a bridge over the game built beside it.
  ///
  /// Logs and the attach file are searched in `appdata` beside the executables, then in the game's local data
  /// directory. When the game is missing or does not describe itself, the bridge logs a warning and lists only its own
  /// tools.
  pub fn locate() -> Self {
    let executable: PathBuf = std::env::current_exe()
      .ok()
      .and_then(|bridge| bridge.parent().map(PathBuf::from))
      .unwrap_or_default()
      .join(format!("xrf-game{}", std::env::consts::EXE_SUFFIX));
    let data: DataDirectories = DataDirectories::for_identifier(GameLogs::IDENTIFIER);
    let attach_files: Vec<PathBuf> = data
      .get_app_data_directories()
      .into_iter()
      .map(|directory| directory.join(GameAttach::FILE_NAME))
      .collect();
    let description: Option<GameDescription> = GameHelpChild::describe(&executable, GameHelpChild::WAIT)
      .inspect_err(|reason| log::warn!("{}", Self::describe_own_tools_alone(&executable, reason)))
      .ok();

    Self::new(executable, GameLogs::locate(), attach_files)
      .with_build(GameBridgeBuild::locate())
      .with_description(description)
  }

  /// Formats the warning that `executable` does not describe itself for `reason`, so only the bridge's tools are
  /// listed.
  pub(crate) fn describe_own_tools_alone(executable: &Path, reason: &str) -> String {
    format!(
      "The bridge lists its own tools alone, as the game '{}' does not describe itself: {reason}. Build it with `cargo \
       make build-game` in xrf-tools; the next game_start lists its tools",
      executable.display()
    )
  }

  /// Appends any newer bridge build notice to `answer`.
  fn tell_newer(&self, answer: String) -> String {
    match self.build.as_ref().and_then(GameBridgeBuild::describe_newer) {
      Some(newer) => format!("{answer}\n{newer}"),
      None => answer,
    }
  }

  /// Starts the game with `launch` and waits up to 300 s (`READY_WAIT`) until it is ready.
  ///
  /// A game with a spawn, save or replay is ready once its level is drawn whole; one without is ready after its first
  /// frame. The game judges which options go together.
  ///
  /// # Errors
  ///
  /// Returns an error when a value is out of bounds (`GameLaunch::check`), a game already runs, the game cannot start,
  /// refuses its command line ([`GameFailure::Start`]) or exits early, or it is not ready in time, which stops it.
  pub fn start(&mut self, launch: &GameLaunch) -> Result<String, GameFailure> {
    if let Some(reason) = launch.check() {
      return Err(GameFailure::refused(reason));
    }

    self.refuse_second()?;

    // Drops a game that exited unnoticed.
    self.game = None;

    let mut game: GameChild =
      GameChild::start(&self.executable, &launch.create_command_line()).map_err(GameFailure::of_error)?;

    match game.channel.wait_ready(Self::READY_WAIT) {
      Ok(GameEvent::Ready {
        level: shown,
        description_digest,
        is_development,
      }) => {
        let run: &str = Self::name_level(is_development);

        self.game = Some(GameLink::Child(game));
        self.learn(description_digest, is_development);

        Ok(self.tell_newer(match shown {
          Some(level) => format!("The game shows '{level}' in a {run} run"),
          None => format!("The game runs with no game started in a {run} run; game_console 'start all' starts one"),
        }))
      }
      Err(error) if Self::is_gone(&error) => Err(self.describe_unready(game)),
      Err(_) => Err(GameFailure::Lost(format!(
        "The game was not ready within {} s; it is stopped",
        Self::READY_WAIT.as_secs()
      ))),
    }
  }

  /// Replays the recording of `launch` fast-forwarded to its end and returns the verdict once the game exits.
  ///
  /// Exit code 0 passes: every digest matched, or the replay was recorded again. The answer holds the seconds taken and
  /// the log's lines about the replay. The game is not driven afterwards.
  ///
  /// # Errors
  ///
  /// Returns [`GameFailure::Check`] when the replay parted from its recording ([`GameLaunch::PARTED_EXIT_CODE`]),
  /// [`GameFailure::Start`] when the game refused its command line, and another failure when `launch` is invalid, a
  /// game is already driven, or the game cannot start, exits otherwise or outlasts `within`, which stops it.
  pub fn verify_replay(&mut self, launch: &GameLaunch, within: Duration) -> Result<String, GameFailure> {
    let checked: GameLaunch = Self::create_verify(launch)?;

    self.refuse_second()?;
    self.game = None;

    let started: Instant = Instant::now();
    let line: Vec<String> = checked.create_command_line();
    // Leaving either branch drops the game, which stops one still running.
    let (process, exited): (u32, Option<GameExit>) = if checked.is_headless {
      let mut game: GameHeadlessChild =
        GameHeadlessChild::start(&self.executable, &line).map_err(GameFailure::of_error)?;
      let exited: Option<GameExit> = game.wait_exit(within);

      if exited.is_some_and(GameExit::is_start_refused) {
        return Err(GameFailure::refused_start(game.read_errors()));
      }

      (game.get_process(), exited)
    } else {
      let mut game: GameChild = GameChild::start(&self.executable, &line).map_err(GameFailure::of_error)?;
      let exited: Option<GameExit> = game.wait_exit(within);

      if exited.is_some_and(GameExit::is_start_refused) {
        return Err(GameFailure::refused_start(game.read_errors()));
      }

      (game.get_process(), exited)
    };
    let Some(exit) = exited else {
      return Err(GameFailure::Lost(format!(
        "The replay did not end within {} s; the game is stopped. {}",
        within.as_secs(),
        self.logs.describe_end(process)
      )));
    };
    let taken: f32 = started.elapsed().as_secs_f32();
    let is_passed: bool = match exit.code {
      Some(0) => true,
      Some(code) if code == i32::from(GameLaunch::PARTED_EXIT_CODE) => false,
      _ => {
        return Err(GameFailure::Lost(format!(
          "The game exited with {exit} before the replay's verdict, after {taken:.1} s. {}",
          self.logs.describe_end(process)
        )));
      }
    };
    let lines: String = self
      .logs
      .read(
        &GameLogQuery {
          lines: Self::VERDICT_LINES,
          level: LevelFilter::Info,
          text: Some(String::from("replay")),
          after: None,
        },
        Some(process),
      )
      .unwrap_or_else(|error| format!("Its log does not read: {error}"));

    if is_passed {
      Ok(self.tell_newer(format!("The replay passed in {taken:.1} s ({exit}).\n{lines}")))
    } else {
      Err(GameFailure::Check(format!(
        "The replay parted from its recording, its end reached in {taken:.1} s ({exit}).\n{lines}"
      )))
    }
  }

  /// Returns the start `verify_replay` runs: a headless `launch` as given, a windowed one fast-forwarded, exiting at
  /// the replay's end and with window input off.
  ///
  /// # Errors
  ///
  /// Returns a refusal when `launch` names no replay or has a value out of bounds (`GameLaunch::check`).
  pub(crate) fn create_verify(launch: &GameLaunch) -> Result<GameLaunch, GameFailure> {
    let checked: GameLaunch = if launch.is_headless {
      launch.clone()
    } else {
      GameLaunch {
        is_fast_forward: true,
        is_exit_at_end: true,
        window_input: Some(GameLaunchWindowInput::Off),
        ..launch.clone()
      }
    };

    if checked.replay.is_none() {
      return Err(GameFailure::refused("'replay' names the recording to verify"));
    }

    if let Some(reason) = checked.check() {
      return Err(GameFailure::refused(reason));
    }

    Ok(checked)
  }

  /// Attaches to a game started with `--listen` through the first attach file found, checking it with a `describe`
  /// request.
  ///
  /// A file whose process no longer runs the game is reported as stale and kept. The bridge never connects to its port,
  /// which may belong to another program.
  ///
  /// # Errors
  ///
  /// Returns an error when a game is already driven, none listens, the file is stale, or the game does not answer.
  pub fn attach(&mut self) -> Result<String, GameFailure> {
    self.refuse_second()?;

    let file: &PathBuf = self
      .attach_files
      .iter()
      .find(|file| file.is_file())
      .ok_or_else(|| GameFailure::refused("no game listens; start one by hand with --listen, or use game_start"))?;
    let read: Vec<u8> =
      xrf_fs::read(file).map_err(|error| GameFailure::refused(format!("'{}': {error}", file.display())))?;
    let attach: GameAttach = serde_json::from_slice(&read)
      .map_err(|error| GameFailure::refused(format!("'{}' does not read: {error}", file.display())))?;
    let image: String = self
      .executable
      .file_name()
      .map_or_else(String::new, |name| name.to_string_lossy().into_owned());

    if GameProcess::new(attach.process, &image).is_running() == Some(false) {
      return Err(GameFailure::refused(format!(
        "'{}' is left over from a game that no longer runs (process {}); start one by hand with --listen, or use \
         game_start",
        file.display(),
        attach.process
      )));
    }

    let mut game: GameAttached = GameAttached::connect(attach).map_err(|error| {
      GameFailure::Lost(format!(
        "The game '{}' names does not answer ({error}); it may have crashed",
        file.display()
      ))
    })?;

    let response: GameResponse = game
      .channel
      .request(GameRequestKind::Describe, GameRequest::ANSWER_WAIT)
      .map_err(GameFailure::of_error)?;

    let GameAttach {
      process,
      description_digest,
      is_development,
      ..
    } = game.attach;
    let answer: String = format!(
      "Attached to the game (process {process}) in a {} run",
      Self::name_level(is_development)
    );

    self.game = Some(GameLink::Attached(game));
    self.is_development = is_development;

    if GameDescribed::is_other(self.described.as_ref(), description_digest) {
      self.take_description(Self::read_response(response));
    }

    Ok(self.tell_newer(answer))
  }

  /// Takes the started game's run level, and requests its description when `digest` differs from the listed one.
  fn learn(&mut self, digest: GameDescriptionDigest, is_development: bool) {
    self.is_development = is_development;

    if GameDescribed::is_other(self.described.as_ref(), digest) {
      let answered: Result<Option<Value>, GameFailure> = self.ask_result(GameRequestKind::Describe);

      self.take_description(answered);
    }
  }

  /// Lists tools from the description in a `describe` answer; without a readable one, logs a warning and keeps the old.
  fn take_description(&mut self, answered: Result<Option<Value>, GameFailure>) {
    let described: Result<GameDescription, String> = answered
      .map_err(|failure| failure.to_string())
      .and_then(|result| GameDescribed::read_answer(result.unwrap_or_default()));

    match described {
      Ok(description) => self.described = Some(GameDescribed::new(description)),
      Err(reason) => {
        log::warn!("The bridge lists the tools it listed, as the game it drives does not describe itself: {reason}");
      }
    }
  }

  /// Leaves an attached game running, dropping its pending answers and releasing held input; quits a child game.
  ///
  /// # Errors
  ///
  /// Returns an error when a child's exit cannot be awaited.
  pub fn detach(&mut self) -> Result<String, GameFailure> {
    match self.game.take() {
      Some(GameLink::Attached(mut game)) => {
        game.leave();

        Ok(String::from("Detached; the game plays on"))
      }
      Some(GameLink::Child(game)) => Ok(format!(
        "The game was the bridge's own, so it quit with {}",
        game.quit().map_err(GameFailure::of_error)?
      )),
      None => Ok(String::from("No game is driven")),
    }
  }

  /// Sends a request to the driven game and returns its answer as text.
  ///
  /// The bridge waits [`GameRequest::ANSWER_WAIT`], plus a wait request's own timeout.
  ///
  /// # Errors
  ///
  /// Returns an error when the request is out of bounds (`GameRequestKind::check`), no game is driven, the answer is
  /// late, or the game refuses. A game found gone is released and reported with its exit code and its log's panics and
  /// last errors.
  pub fn ask(&mut self, kind: GameRequestKind) -> Result<String, GameFailure> {
    Ok(match self.ask_result(kind)? {
      Some(result) => serde_json::to_string_pretty(&result).unwrap_or_else(|_| result.to_string()),
      None => String::from("done"),
    })
  }

  /// Sends a request as [`Self::ask`] does and returns its raw result, `None` for an answer without one.
  ///
  /// # Errors
  ///
  /// Returns what [`Self::ask`] returns.
  pub fn ask_result(&mut self, kind: GameRequestKind) -> Result<Option<Value>, GameFailure> {
    if let Some(reason) = kind.check() {
      return Err(GameFailure::refused(reason));
    }

    let within: Duration = match &kind {
      GameRequestKind::Wait(request) => request.get_timeout() + GameRequest::ANSWER_WAIT,
      _ => GameRequest::ANSWER_WAIT,
    };
    let game: &mut GameLink = self
      .game
      .as_mut()
      .ok_or_else(|| GameFailure::refused("no game runs; start one with game_start or attach with game_attach"))?;

    if !game.is_running() {
      return Err(self.describe_gone_link("since the last request"));
    }

    let response: GameResponse = match game.get_channel_mut().request(kind, within) {
      Ok(response) => response,
      Err(error) if Self::is_gone(&error) => return Err(self.describe_gone_link("while answering the request")),
      Err(error) => return Err(GameFailure::of_error(error)),
    };

    Self::read_response(response)
  }

  /// Returns the result in `response`, or the game's refusal.
  fn read_response(response: GameResponse) -> Result<Option<Value>, GameFailure> {
    if response.ok {
      Ok(response.result)
    } else {
      Err(GameFailure::of_refusal(response))
    }
  }

  /// Reads `query` records from the driven game's log, or the newest log when none is driven (`GameLogs::read`).
  ///
  /// # Errors
  ///
  /// Returns an error when no log can be read.
  pub(crate) fn read_log(&self, query: &GameLogQuery) -> Result<String, GameFailure> {
    self.logs.read(query, self.get_driven()).map_err(GameFailure::of_error)
  }

  /// Reads warnings and errors from the driven game's log, or the newest, since start or after `after`
  /// (`GameLogs::read_errors`).
  ///
  /// # Errors
  ///
  /// Returns an error when no log can be read.
  pub(crate) fn read_errors(&self, after: Option<&GameLogMark>) -> Result<String, GameFailure> {
    self
      .logs
      .read_errors(after, self.get_driven())
      .map_err(GameFailure::of_error)
  }

  /// Quits the driven game: closes a child and awaits its exit, or requests an attached game to quit.
  ///
  /// # Errors
  ///
  /// Returns an error when a child's exit cannot be awaited or an attached game refuses the quit.
  pub fn quit(&mut self) -> Result<String, GameFailure> {
    match self.game.take() {
      Some(GameLink::Child(game)) => Ok(format!(
        "The game exited with {}",
        game.quit().map_err(GameFailure::of_error)?
      )),
      Some(GameLink::Attached(mut game)) => {
        game
          .channel
          .request(GameRequestKind::Quit, GameRequest::ANSWER_WAIT)
          .map_err(GameFailure::of_error)?;

        Ok(String::from("The attached game is quitting"))
      }
      None => Ok(String::from("No game runs")),
    }
  }

  /// Returns the driven game's process id, if any.
  fn get_driven(&self) -> Option<u32> {
    self.game.as_ref().map(GameLink::get_process)
  }

  /// Returns whether `error` means the game is gone: a closed stream or connection.
  fn is_gone(error: &XrfError) -> bool {
    matches!(
      error,
      XrfError::Io {
        kind: ErrorKind::BrokenPipe | ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted,
        ..
      }
    )
  }

  /// Describes a child `game` that closed its output before it was ready: as a refused start with the end of its
  /// standard error, or as gone.
  fn describe_unready(&self, mut game: GameChild) -> GameFailure {
    match game.wait_exit(Self::EXIT_WAIT) {
      Some(exit) if exit.is_start_refused() => GameFailure::refused_start(game.read_errors()),
      _ => self.describe_gone(GameLink::Child(game), "before it stood ready"),
    }
  }

  /// Releases the driven game as gone during `when`, describing how (`describe_gone`).
  fn describe_gone_link(&mut self, when: &str) -> GameFailure {
    match self.game.take() {
      Some(game) => self.describe_gone(game, when),
      None => GameFailure::Lost(format!("The game is gone {when}")),
    }
  }

  /// Describes a game gone during `when` by its exit or closed connection and its log's panics and last errors.
  ///
  /// A child gets [`Self::EXIT_WAIT`] to exit; dropping it stops one that has not.
  fn describe_gone(&self, game: GameLink, when: &str) -> GameFailure {
    let gone: GameGone = match game {
      GameLink::Child(mut child) => GameGone {
        said: match child.wait_exit(Self::EXIT_WAIT) {
          Some(exit) => format!("The game exited with {exit} {when}"),
          None => format!(
            "The game closed its output {when} and had not exited {} s later; it is stopped",
            Self::EXIT_WAIT.as_secs()
          ),
        },
        process: child.get_process(),
      },
      GameLink::Attached(attached) => GameGone {
        said: format!("The attached game is gone {when}: its connection closed"),
        process: attached.attach.process,
      },
    };

    GameFailure::Lost(format!("{}. {}", gone.said, self.logs.describe_end(gone.process)))
  }

  /// Refuses a second game while one is driven.
  fn refuse_second(&mut self) -> Result<(), GameFailure> {
    if self.game.as_mut().is_some_and(GameLink::is_running) {
      return Err(GameFailure::refused(
        "a game is driven already; quit it or game_detach first",
      ));
    }

    Ok(())
  }
}
