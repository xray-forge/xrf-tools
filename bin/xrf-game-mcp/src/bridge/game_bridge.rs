use std::fs;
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

/// Bridge tool backend: starts the game as a child or attaches to one started with `--listen`, and sends it requests;
/// also reads game logs from disk, with or without a running game. Every failure names who failed (`GameFailure`). It
/// keeps the description of the game it lists tools from: the built game's (`help --json`) from its start, then a
/// driven game's own wherever its `ready` event or attach file tells another digest (`describe`); and the level of the
/// run it lists them for, as the same event or file tells it.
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
  /// The description its tools are listed from; `None` while no game described itself.
  described: Option<GameDescribed>,
  /// Whether its tools are listed for a development run: the level the last game started or attached to told, and
  /// development before any, so everything described is listed.
  is_development: bool,
}

impl GameBridge {
  /// Start timeout for the game to stand ready; a first run compiles the renderer's shaders.
  const READY_WAIT: Duration = Duration::from_secs(300);

  /// Time a game with closed output gets to exit before it counts as hung; a panicking game unwinds and writes its log
  /// first.
  const EXIT_WAIT: Duration = Duration::from_secs(5);

  /// Log lines about a verified replay its answer quotes, the verdict last.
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

  /// Returns the bridge listing tools from `description`, as the game describing it offers them.
  #[must_use]
  pub fn with_description(mut self, description: Option<GameDescription>) -> Self {
    self.described = description.map(GameDescribed::new);

    self
  }

  /// The description its tools are listed from; `None` while no game described itself.
  pub fn get_described(&self) -> Option<&GameDescribed> {
    self.described.as_ref()
  }

  /// Whether its tools are listed for a development run, every command described offered; a release run offers only
  /// those it runs. The last game started or attached to tells it, and before any it is development.
  pub fn is_development(&self) -> bool {
    self.is_development
  }

  /// The word naming a run's level in an answer: `development` or `release`.
  fn name_level(is_development: bool) -> &'static str {
    match is_development {
      true => "development",
      false => "release",
    }
  }

  /// Returns the bridge reporting, on start or attach, any build newer than `build`'s running one.
  #[must_use]
  pub fn with_build(mut self, build: Option<GameBridgeBuild>) -> Self {
    self.build = build;

    self
  }

  /// Creates a bridge over the game built beside it, with logs and attach file in `appdata` beside the executables,
  /// else its local data directory; it reports newer bridge builds (`GameBridgeBuild`) and lists the tools the built
  /// game describes (`help --json`), its own alone where none is built or it does not describe itself, which it logs.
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

  /// Says why the bridge lists its own tools alone, the game `executable` not describing itself for `reason`, and what
  /// lists the game's.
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

  /// Starts the game as `launch` asks and waits up to [`Self::READY_WAIT`] for it to stand ready: the game its
  /// spawn, save or replay starts played with its level drawn whole, or its first frame drawn with none started. Which
  /// options go together is the game's to judge: one refusing its command line exits before standing ready, saying why
  /// on standard error.
  ///
  /// # Errors
  ///
  /// Returns an error when a value of `launch` is past its bound (`GameLaunch::check`), a game already runs, it cannot
  /// start, it refuses its start ([`GameFailure::Start`], its standard error's tail), it exits first otherwise (its log
  /// says why), or it is not ready in time, which stops it.
  pub fn start(&mut self, launch: &GameLaunch) -> Result<String, GameFailure> {
    if let Some(reason) = launch.check() {
      return Err(GameFailure::refused(reason));
    }

    self.refuse_second()?;

    // A game that exited unseen is let go before its successor starts.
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

  /// Replays the recording `launch` names to its end as a check, fast-forwarded (`create_verify`), and answers once
  /// the game exits there within `within`: passed when every digest matched or it was recorded again (exit code 0),
  /// with the seconds taken and the log's lines about the replay. A headless `launch` runs the game's `verify`, with no
  /// window, asking it nothing; a windowed one runs its `replay` as `start` does, its window input off. The game
  /// started is never left driven.
  ///
  /// # Errors
  ///
  /// Returns a failed check ([`GameFailure::Check`]) with the same lines when the replay parted from its recording
  /// ([`GameLaunch::PARTED_EXIT_CODE`]); the game's refusal of its start ([`GameFailure::Start`]) when it refused its
  /// command line, as `verify` beside a preset; an error when a value of `launch` is past its bound or it names
  /// no replay, a game is already driven, the game cannot start, exits otherwise (its log's errors said), or does not
  /// end within `within`, which stops it.
  pub fn verify_replay(&mut self, launch: &GameLaunch, within: Duration) -> Result<String, GameFailure> {
    let checked: GameLaunch = Self::create_verify(launch)?;

    self.refuse_second()?;
    self.game = None;

    let started: Instant = Instant::now();
    let line: Vec<String> = checked.create_command_line();
    // The game is dropped once it exits or the wait ends, stopping one still running.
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

  /// Returns the start `verify_replay` runs for `launch`: a headless one as given, the game's `verify` fast-forwarding
  /// its replay to its end; a windowed one fast-forwarded, ended at its end and with window input off. Which options go
  /// together is the game's to judge.
  ///
  /// # Errors
  ///
  /// Returns a refusal when `launch` names no replay or a value past its bound (`GameLaunch::check`).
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

  /// Attaches to a game started with `--listen`, from the first attach file found, and confirms it answers by having
  /// it describe itself (`describe`). A file whose process no longer runs the game is reported as stale, left in place,
  /// and never connected to, since its port may belong to another program.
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
      fs::read(file).map_err(|error| GameFailure::refused(format!("'{}': {error}", file.display())))?;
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

  /// Learns what the started game offers, from its `ready` event: the run's level, `is_development`, and, where its
  /// `digest` differs from the listed description's, its description, asked for (`describe`).
  fn learn(&mut self, digest: GameDescriptionDigest, is_development: bool) {
    self.is_development = is_development;

    if GameDescribed::is_other(self.described.as_ref(), digest) {
      let answered: Result<Option<Value>, GameFailure> = self.ask_result(GameRequestKind::Describe);

      self.take_description(answered);
    }
  }

  /// Takes the description the driven game `answered` a `describe` with as the one tools are listed from. A game that
  /// gave none leaves the description as it stands, which it logs; the game is driven all the same.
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

  /// Leaves an attached game, which keeps running, dropping pending answers and having the game release held input; a
  /// child game is quit instead.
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

  /// Sends a request to the driven game and returns its answer, refusing out-of-bounds requests first
  /// (`GameRequestKind::check`). The bridge waits [`GameRequest::ANSWER_WAIT`], plus a wait request's own timeout.
  ///
  /// # Errors
  ///
  /// Returns an error when the bridge refuses, no game is driven, the answer is late, or the game fails. A game that
  /// exited or closed its stream is reported gone, with a child's exit code and its log's panics and last errors, and
  /// released so the next `start` needs no quit.
  pub fn ask(&mut self, kind: GameRequestKind) -> Result<String, GameFailure> {
    Ok(match self.ask_result(kind)? {
      Some(result) => serde_json::to_string_pretty(&result).unwrap_or_else(|_| result.to_string()),
      None => String::from("done"),
    })
  }

  /// Sends a request to the driven game as [`Self::ask`] does, returning its result as the game wrote it; none for an
  /// answer with none.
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

  /// The result `response` carries, or the game's refusal.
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

  /// Quits the driven game: a child is closed and awaited; an attached game is asked to quit, as its close button does.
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

  /// Describes a child `game` whose output closed before it stood ready: its refusal of its start where it exited so
  /// ([`GameExit::is_start_refused`]), with the end of its standard error, else as gone (`describe_gone`).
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

  /// Describes a game gone during `when`: a child's exit, briefly awaited, or an attached game's closed connection,
  /// plus its log's panics and last errors. The game is then dropped, stopping a child that has not exited.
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
