use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::Duration;

use xrf_directories::DataDirectories;
use xrf_error::XrfError;

use crate::bridge::game_attached::GameAttached;
use crate::bridge::game_bridge_build::GameBridgeBuild;
use crate::bridge::game_child::GameChild;
use crate::bridge::game_failure::GameFailure;
use crate::bridge::game_gone::GameGone;
use crate::bridge::game_launch::GameLaunch;
use crate::bridge::game_link::GameLink;
use crate::bridge::game_process::GameProcess;
use crate::bridge::log::game_log_mark::GameLogMark;
use crate::bridge::log::game_log_query::GameLogQuery;
use crate::bridge::log::game_logs::GameLogs;
use crate::wire::game_attach::GameAttach;
use crate::wire::game_read_subject::GameReadSubject;
use crate::wire::game_request::GameRequest;
use crate::wire::game_request_kind::GameRequestKind;
use crate::wire::game_response::GameResponse;
use crate::wire::game_wait_request::GameWaitRequest;

/// What the bridge does for each of its tools: starts the game beside it as its child, or attaches to one started by
/// hand with `--listen`, and asks it; or reads its log from disk, which answers whether a game runs or not. Every
/// failure says who failed (`GameFailure`).
pub struct GameBridge {
  /// The game's executable, started as the bridge's child.
  executable: PathBuf,
  /// The game's logs on disk.
  logs: GameLogs,
  /// Where a listening game writes how to attach to it, best first.
  attach_files: Vec<PathBuf>,
  /// The game driven, none while none is.
  game: Option<GameLink>,
  /// Which build of the bridge runs, against the one built beside it; none where it is not known.
  build: Option<GameBridgeBuild>,
}

impl GameBridge {
  /// How long a start waits for the level: a first run compiles the renderer's shaders.
  const READY_WAIT: Duration = Duration::from_secs(300);

  /// How long a game whose output closed is given to exit before it is said to hang: one that panicked unwinds and
  /// writes its log first.
  const EXIT_WAIT: Duration = Duration::from_secs(5);

  /// The folder the game keeps its own files in under `appdata`, as the game names it.
  const FOLDER: &'static str = "xrf-game";

  /// A bridge over `executable`, the game's, its logs in `logs`, a listening game's attach file among `attach_files`.
  pub fn new(executable: PathBuf, logs: GameLogs, attach_files: Vec<PathBuf>) -> Self {
    Self {
      executable,
      logs,
      attach_files,
      game: None,
      build: None,
    }
  }

  /// The bridge telling, as a game starts or is attached to, where a build newer than `build`'s running one stands.
  #[must_use]
  pub fn with_build(mut self, build: Option<GameBridgeBuild>) -> Self {
    self.build = build;

    self
  }

  /// A bridge over the game built beside it, its logs and its attach file where the game writes them: its own folder
  /// beside the executable both sit beside, else its local data directory; it tells of a newer build of itself beside
  /// it (`GameBridgeBuild`).
  pub fn locate() -> Self {
    let executable: PathBuf = std::env::current_exe()
      .ok()
      .and_then(|bridge| bridge.parent().map(PathBuf::from))
      .unwrap_or_default()
      .join(format!("xrf-game{}", std::env::consts::EXE_SUFFIX));
    let data: DataDirectories = DataDirectories::for_identifier(GameLogs::IDENTIFIER);
    let attach_files: Vec<PathBuf> = DataDirectories::get_writable_executable_directory()
      .map(|directory| directory.join(DataDirectories::APP_DATA_DIRECTORY).join(Self::FOLDER))
      .into_iter()
      .chain(data.get_local_data().map(PathBuf::from))
      .map(|directory| directory.join(GameAttach::FILE_NAME))
      .collect();

    Self::new(executable, GameLogs::locate(), attach_files).with_build(GameBridgeBuild::locate())
  }

  /// `answer` with what the session is told of a newer build of the bridge, where one stands.
  fn tell_newer(&self, answer: String) -> String {
    match self.build.as_ref().and_then(GameBridgeBuild::describe_newer) {
      Some(newer) => format!("{answer}\n{newer}"),
      None => answer,
    }
  }

  /// Starts the game as `launch` asks and waits until it shows its level, up to [`Self::READY_WAIT`].
  ///
  /// # Errors
  ///
  /// Returns why it did not come up: `launch` refused before anything starts (`GameLaunch::check`), one runs already,
  /// it cannot start, it exited first (its log says why), or it showed no level in time and was stopped.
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
      Ok(shown) => {
        self.game = Some(GameLink::Child(game));

        Ok(self.tell_newer(format!("The game shows '{shown}'")))
      }
      Err(error) if Self::is_gone(&error) => {
        Err(self.describe_gone(GameLink::Child(game), "before it showed the level"))
      }
      Err(_) => Err(GameFailure::Lost(format!(
        "The game showed no level within {} s; it is stopped",
        Self::READY_WAIT.as_secs()
      ))),
    }
  }

  /// Attaches to the game started by hand with `--listen`, read from the first attach file found, and confirms it
  /// answers. A file whose process no longer runs the game is one a game that crashed left behind, said as such and
  /// left in place, and never connected to: its port may be another program's by now.
  ///
  /// # Errors
  ///
  /// Returns why it cannot attach: one is driven already, no game listens, the file is left over from a game that no
  /// longer runs, or it does not answer.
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

    game
      .channel
      .request(
        GameRequestKind::Read {
          subject: GameReadSubject::Status,
        },
        GameRequest::ANSWER_WAIT,
      )
      .map_err(GameFailure::of_error)?;

    let answer: String = format!(
      "Attached to the game showing '{}' (process {})",
      game.attach.level, game.attach.process
    );

    self.game = Some(GameLink::Attached(game));

    Ok(self.tell_newer(answer))
  }

  /// Leaves the game attached to, which plays on, its pending answers dropped and its held input let go by the game;
  /// a game started as the bridge's child is quit instead.
  ///
  /// # Errors
  ///
  /// Returns why a child's exit could not be waited for.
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

  /// Asks the game driven, answering what it found; refused before it is sent where it is out of bounds
  /// (`GameRequestKind::check`). The bridge waits [`GameRequest::ANSWER_WAIT`] for the answer, and a wait its own
  /// timeout beside it, for that request alone.
  ///
  /// # Errors
  ///
  /// Returns why it could not answer: refused by the bridge, no game is driven, it did not answer in time, or it failed
  /// the request. A game that exited, or whose output or connection closed, is said to be gone, a child with its exit
  /// code, and its log's panics and last errors are carried; it is let go, so the next `start` needs no quit.
  pub fn ask(&mut self, kind: GameRequestKind) -> Result<String, GameFailure> {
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

    match (response.ok, response.result) {
      (true, Some(result)) => Ok(serde_json::to_string_pretty(&result).unwrap_or_else(|_| result.to_string())),
      (true, None) => Ok(String::from("done")),
      (false, _) => Err(GameFailure::Game(response.error.unwrap_or_default())),
    }
  }

  /// Asks the game driven to wait as `request` asks (`ask`).
  ///
  /// # Errors
  ///
  /// Returns why it was not met, in the game's words, or why it was refused or not answered, as `ask`.
  pub fn wait(&mut self, request: GameWaitRequest) -> Result<String, GameFailure> {
    self.ask(GameRequestKind::Wait(request))
  }

  /// The records of the driven game's log, or of the newest while none is driven, `query` asks for
  /// (`GameLogs::read`).
  ///
  /// # Errors
  ///
  /// Returns why no log can be read.
  pub(crate) fn read_log(&self, query: &GameLogQuery) -> Result<String, GameFailure> {
    self.logs.read(query, self.get_driven()).map_err(GameFailure::of_error)
  }

  /// The warnings and errors of the driven game's log, or of the newest while none is driven, since it started or
  /// after `after` (`GameLogs::read_errors`).
  ///
  /// # Errors
  ///
  /// Returns why no log can be read.
  pub(crate) fn read_errors(&self, after: Option<&GameLogMark>) -> Result<String, GameFailure> {
    self
      .logs
      .read_errors(after, self.get_driven())
      .map_err(GameFailure::of_error)
  }

  /// Quits the game driven: a child is closed and waited for; an attached game is asked to quit, as its close button
  /// does.
  ///
  /// # Errors
  ///
  /// Returns why a child's exit could not be waited for, or an attached game did not take the quit.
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

  /// The driven game's process, none while none is driven.
  fn get_driven(&self) -> Option<u32> {
    self.game.as_ref().map(GameLink::get_process)
  }

  /// Whether `error`, a request's or a start's, says the game is gone: its input or output, or its connection, closed.
  fn is_gone(error: &XrfError) -> bool {
    matches!(
      error,
      XrfError::Io {
        kind: ErrorKind::BrokenPipe | ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted,
        ..
      }
    )
  }

  /// Lets the game driven go as gone `when`, answering how (`describe_gone`).
  fn describe_gone_link(&mut self, when: &str) -> GameFailure {
    match self.game.take() {
      Some(game) => self.describe_gone(game, when),
      None => GameFailure::Lost(format!("The game is gone {when}")),
    }
  }

  /// What a game gone `when` left: a child's exit, waited for a little as one whose output closed is exiting, or an
  /// attached game's closed connection, then its log's panics and last errors. The game is dropped after: a child that
  /// has not exited is stopped.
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
