use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::Waker;
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use xrf_error::{XrfError, XrfResult};
use xrf_game_wire::{
  GameAttach, GameDescribeResult, GameDescription, GameDescriptionDigest, GameEvent, GameLaunch, GameRequest,
  GameResponse,
};

use crate::game_endpoint_inbox::GameEndpointInbox;
use crate::game_endpoint_message::GameEndpointMessage;
use crate::game_endpoint_output::GameEndpointOutput;
use crate::game_endpoint_report::GameEndpointReport;

/// Game side of the control endpoint: a thread reads request lines into a channel that the game drains between frames,
/// and answers go to the driver one per line.
///
/// - Started by the bridge (`start`), it uses standard input and output. The end of input quits the game, so a dead
///   bridge never leaves a game holding its executable.
/// - Started by hand (`listen`), it listens on a loopback port and writes `GameAttach` to the game directory, removed
///   on exit. A connection's first line must be the run's token, one connection drives at a time, and its leaving quits
///   nothing.
///
/// The `ready` event and the attach file carry the run's level and the digest of the description, so a bridge requests
/// the description only when its copy differs.
pub struct GameEndpoint {
  messages: Receiver<GameEndpointMessage>,
  output: GameEndpointOutput,
  /// Description of the game's interfaces with the run's level, the answer to `describe`.
  described: GameDescribeResult,
  /// Digest of the description, sent with `ready` and in the attach file.
  digest: GameDescriptionDigest,
  /// Attach file this endpoint wrote, removed on drop.
  attach_file: Option<PathBuf>,
  /// Log of the session, which records every request taken and answer sent.
  report: GameEndpointReport,
}

impl GameEndpoint {
  /// Time limit for a connection to send its whole token line.
  const TOKEN_WAIT: Duration = Duration::from_secs(5);

  /// Maximum token line length in bytes; tokens are 32 hex digits.
  const LONGEST_TOKEN: usize = 64;

  /// Starts reading standard input for a game that offers `described`, waking the game through `waker` on each request.
  ///
  /// # Errors
  ///
  /// Returns an error when the reader thread cannot start.
  pub fn start(described: GameDescribeResult, waker: Waker) -> XrfResult<Self> {
    let (sender, messages) = mpsc::channel::<GameEndpointMessage>();
    let inbox: GameEndpointInbox = GameEndpointInbox { sender, waker };

    thread::Builder::new()
      .name(String::from("xrf-game-endpoint"))
      .spawn(move || Self::read_requests(io::stdin().lock(), &inbox))?;

    log::info!(target: GameLaunch::LOG_TARGET, "Control endpoint reads the game's standard input");

    Ok(Self {
      messages,
      output: Arc::new(Mutex::new(Some(Box::new(io::stdout())))),
      digest: GameDescriptionDigest::of(&described.description),
      described,
      attach_file: None,
      report: GameEndpointReport::default(),
    })
  }

  /// Listens on a loopback port for a game that offers `described`, waking the game through `waker` on each request.
  /// Writes `attach.json` for this process to `directory`.
  ///
  /// # Errors
  ///
  /// Returns an error when the port, attach file or listener thread fails.
  pub fn listen(directory: &Path, described: GameDescribeResult, waker: Waker) -> XrfResult<Self> {
    Self::listen_with_token_wait(directory, described, waker, Self::TOKEN_WAIT)
  }

  /// Listens as [`Self::listen`] does, giving each connection `token_wait` to send its token line.
  ///
  /// # Errors
  ///
  /// Returns an error when the port, attach file or listener thread fails.
  pub(crate) fn listen_with_token_wait(
    directory: &Path,
    described: GameDescribeResult,
    waker: Waker,
    token_wait: Duration,
  ) -> XrfResult<Self> {
    let digest: GameDescriptionDigest = GameDescriptionDigest::of(&described.description);
    let listener: TcpListener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let attach: GameAttach = GameAttach {
      port: listener.local_addr()?.port(),
      token: uuid::Uuid::new_v4().simple().to_string(),
      process: std::process::id(),
      description_digest: digest,
      is_development: described.is_development,
    };
    let attach_file: PathBuf = directory.join(GameAttach::FILE_NAME);

    xrf_fs::create_dir_all(directory)?;
    xrf_fs::write(
      &attach_file,
      serde_json::to_vec_pretty(&attach).map_err(|error| XrfError::serialization(error.to_string()))?,
    )?;

    let (sender, messages) = mpsc::channel::<GameEndpointMessage>();
    let inbox: GameEndpointInbox = GameEndpointInbox { sender, waker };
    let output: GameEndpointOutput = Arc::new(Mutex::new(None));
    let driven: GameEndpointOutput = Arc::clone(&output);
    let token: String = attach.token;

    thread::Builder::new()
      .name(String::from("xrf-game-endpoint-listen"))
      .spawn(move || Self::serve_attached(&listener, &token, token_wait, &inbox, &driven))?;

    log::info!(
      target: GameLaunch::LOG_TARGET,
      "Control endpoint listens on 127.0.0.1:{}; a bridge attaches by '{}'",
      attach.port,
      attach_file.display()
    );

    Ok(Self {
      messages,
      output,
      described,
      digest,
      attach_file: Some(attach_file),
      report: GameEndpointReport::default(),
    })
  }

  /// Returns the description of the game's interfaces.
  pub fn get_description(&self) -> &GameDescription {
    &self.described.description
  }

  /// Returns the description with the run's level, the answer to `describe`.
  pub fn get_described(&self) -> &GameDescribeResult {
    &self.described
  }

  /// Takes the next waiting message, if any, logging a request, a refused line or a leave.
  pub fn take_message(&mut self) -> Option<GameEndpointMessage> {
    let message: GameEndpointMessage = self.messages.try_recv().ok()?;

    match &message {
      GameEndpointMessage::Request(GameRequest { id, kind }) => self.report.take(id, kind, Instant::now()),
      GameEndpointMessage::Unreadable(refusal) => self.report.take_unreadable(&refusal.id, Instant::now()),
      GameEndpointMessage::Left => self.report.leave(),
      // Play logs the reason as it quits.
      GameEndpointMessage::Ended => {}
    }

    Some(message)
  }

  /// Writes `response` to the current driver, logging it against its request; dropped when nobody drives.
  pub fn answer(&mut self, response: &GameResponse) {
    self.report.answer(response, Instant::now());
    self.write_line(response);
  }

  /// Sends the `ready` event to the current driver: the shown `level` (`None` with no game started), the description's
  /// digest and the run's level.
  pub fn announce_ready(&self, level: Option<String>) {
    self.write_line(&GameEvent::Ready {
      level,
      description_digest: self.digest,
      is_development: self.described.is_development,
    });
  }

  /// Forwards the requests of the bridge's `input` as [`Self::forward_requests`] does, then reports its end.
  pub(crate) fn read_requests(input: impl BufRead, inbox: &GameEndpointInbox) {
    if Self::forward_requests(input, inbox) {
      inbox.deliver(GameEndpointMessage::Ended);
    }
  }

  /// Forwards each request line of `input` until it ends, and the refusal of a line that has an id but is no request.
  /// Other lines are skipped. Returns whether the game still takes messages.
  pub(crate) fn forward_requests(input: impl BufRead, inbox: &GameEndpointInbox) -> bool {
    for line in input.lines() {
      let line: String = match line {
        Ok(line) => line,
        Err(error) => {
          log::warn!(target: GameLaunch::LOG_TARGET, "Control endpoint cannot read its input: {error}");

          break;
        }
      };

      let message: GameEndpointMessage = match GameRequest::read(&line) {
        Ok(request) => GameEndpointMessage::Request(request),
        Err(_) if line.trim().is_empty() => continue,
        Err(Some(refusal)) => {
          log::warn!(target: GameLaunch::LOG_TARGET, "Control endpoint refuses a line that is no request: {line}");

          GameEndpointMessage::Unreadable(refusal)
        }
        Err(None) => {
          log::warn!(target: GameLaunch::LOG_TARGET, "Control endpoint skips a line that is no request: {line}");

          continue;
        }
      };

      if !inbox.deliver(message) {
        return false;
      }
    }

    true
  }

  /// Reads `stream`'s token line within `wait`, byte by byte so that nothing after it is consumed.
  ///
  /// Returns `None` when the line is late, longer than [`Self::LONGEST_TOKEN`] bytes or not text. A slow client
  /// therefore holds the listener no longer than a silent one.
  pub(crate) fn read_token(stream: &mut TcpStream, wait: Duration) -> Option<String> {
    let deadline: Instant = Instant::now() + wait;
    let mut token: Vec<u8> = Vec::new();
    let mut byte: [u8; 1] = [0];

    loop {
      let left: Duration = deadline
        .checked_duration_since(Instant::now())
        .filter(|left| !left.is_zero())?;

      stream.set_read_timeout(Some(left)).ok()?;

      if stream.read(&mut byte).ok()? == 0 {
        return None;
      }

      if byte[0] == b'\n' {
        return String::from_utf8(token).ok().map(|token| token.trim().to_owned());
      }

      if token.len() == Self::LONGEST_TOKEN {
        return None;
      }

      token.push(byte[0]);
    }
  }

  /// Accepts one connection at a time while the game takes messages. A connection that sends `token` within
  /// `token_wait` drives the game until it leaves, which the game receives as a message.
  fn serve_attached(
    listener: &TcpListener,
    token: &str,
    token_wait: Duration,
    inbox: &GameEndpointInbox,
    output: &GameEndpointOutput,
  ) {
    for stream in listener.incoming() {
      let mut stream: TcpStream = match stream {
        Ok(stream) => stream,
        Err(error) => {
          log::warn!(target: GameLaunch::LOG_TARGET, "Control endpoint cannot take a connection: {error}");

          continue;
        }
      };

      if Self::read_token(&mut stream, token_wait).as_deref() != Some(token) {
        log::warn!(target: GameLaunch::LOG_TARGET, "Control endpoint turned away a connection without this run's token");

        continue;
      }

      let Ok(writer) = stream.try_clone() else {
        continue;
      };

      if stream.set_read_timeout(None).is_err() {
        continue;
      }

      log::info!(target: GameLaunch::LOG_TARGET, "A bridge attached to the control endpoint");
      *output.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(writer));

      let is_open: bool = Self::forward_requests(BufReader::new(stream), inbox);

      // The game logs the leave, with the requests it dropped, when it takes the message (`take_message`).
      *output.lock().unwrap_or_else(PoisonError::into_inner) = None;

      if !is_open || !inbox.deliver(GameEndpointMessage::Left) {
        return;
      }
    }
  }

  fn write_line(&self, message: &impl Serialize) {
    let line: String = match serde_json::to_string(message) {
      Ok(line) => line,
      Err(error) => {
        log::error!(target: GameLaunch::LOG_TARGET, "Control endpoint cannot write an answer: {error}");

        return;
      }
    };
    let mut output = self.output.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(writer) = output.as_mut() else {
      return;
    };

    if let Err(error) = writeln!(writer, "{line}").and_then(|()| writer.flush()) {
      log::warn!(target: GameLaunch::LOG_TARGET, "Control endpoint's output is closed: {error}");
    }
  }
}

impl Drop for GameEndpoint {
  fn drop(&mut self) {
    if let Some(file) = &self.attach_file
      && let Err(error) = xrf_fs::remove_file(file)
    {
      log::warn!(target: GameLaunch::LOG_TARGET, "The attach file '{}' was not removed: {error}", file.display());
    }
  }
}
