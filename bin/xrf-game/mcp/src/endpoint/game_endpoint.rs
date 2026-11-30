use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::Waker;
use std::time::{Duration, Instant};
use std::{fs, thread};

use serde::Serialize;
use xrf_error::{XrfError, XrfResult};

use crate::endpoint::game_endpoint_inbox::GameEndpointInbox;
use crate::endpoint::game_endpoint_message::GameEndpointMessage;
use crate::endpoint::game_endpoint_output::GameEndpointOutput;
use crate::wire::game_attach::GameAttach;
use crate::wire::game_event::GameEvent;
use crate::wire::game_request::GameRequest;
use crate::wire::game_response::GameResponse;

/// The game's side of the control endpoint: a thread reading request lines into a channel the game drains between
/// frames, and the driver's stream written a line an answer.
///
/// - Started by the bridge (`start`), it reads the game's standard input and answers on its standard output, and its
///   input ending quits the game, so a bridge that dies leaves no game holding its executable.
/// - Started by hand (`listen`), it listens on a loopback port and writes how to attach (`GameAttach`) into the game's
///   folder, removed as the game exits. A connection's first line must be the run's token; one at a time drives the
///   game, and one leaving quits nothing: the game is told it left, so the next attaches to a game nobody drives.
pub struct GameEndpoint {
  messages: Receiver<GameEndpointMessage>,
  output: GameEndpointOutput,
  /// The attach file this endpoint wrote, removed as it is dropped.
  attach_file: Option<PathBuf>,
}

impl GameEndpoint {
  /// How long a connection is given to send its whole token line, however it trickles it.
  pub(crate) const TOKEN_WAIT: Duration = Duration::from_secs(5);

  /// The longest token line read, in bytes: a token is 32 hexadecimal digits.
  const LONGEST_TOKEN: usize = 64;

  /// Starts reading the game's standard input, waking the game through `waker` as each request arrives.
  ///
  /// # Errors
  ///
  /// Returns why the reader's thread cannot be started.
  pub fn start(waker: Waker) -> XrfResult<Self> {
    let (sender, messages) = mpsc::channel::<GameEndpointMessage>();
    let inbox: GameEndpointInbox = GameEndpointInbox { sender, waker };

    thread::Builder::new()
      .name(String::from("xrf-game-mcp"))
      .spawn(move || Self::read_requests(io::stdin().lock(), &inbox))?;

    log::info!("Control endpoint reads the game's standard input");

    Ok(Self {
      messages,
      output: Arc::new(Mutex::new(Some(Box::new(io::stdout())))),
      attach_file: None,
    })
  }

  /// Listens on a loopback port for a bridge to attach, and writes how into `directory`'s `attach.json`, for the game
  /// showing `level`, waking the game through `waker` as each request arrives.
  ///
  /// # Errors
  ///
  /// Returns why the port cannot be opened, the attach file written, or the listening thread started.
  pub fn listen(directory: &Path, level: &str, waker: Waker) -> XrfResult<Self> {
    let listener: TcpListener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let attach: GameAttach = GameAttach {
      port: listener.local_addr()?.port(),
      token: uuid::Uuid::new_v4().simple().to_string(),
      process: std::process::id(),
      level: level.to_owned(),
    };
    let attach_file: PathBuf = directory.join(GameAttach::FILE_NAME);

    fs::create_dir_all(directory)?;
    fs::write(
      &attach_file,
      serde_json::to_vec_pretty(&attach).map_err(|error| XrfError::new_serialization_error(error.to_string()))?,
    )?;

    let (sender, messages) = mpsc::channel::<GameEndpointMessage>();
    let inbox: GameEndpointInbox = GameEndpointInbox { sender, waker };
    let output: GameEndpointOutput = Arc::new(Mutex::new(None));
    let driven: GameEndpointOutput = Arc::clone(&output);
    let token: String = attach.token;

    thread::Builder::new()
      .name(String::from("xrf-game-mcp-listen"))
      .spawn(move || Self::serve_attached(&listener, &token, &inbox, &driven))?;

    log::info!(
      "Control endpoint listens on 127.0.0.1:{}; a bridge attaches by '{}'",
      attach.port,
      attach_file.display()
    );

    Ok(Self {
      messages,
      output,
      attach_file: Some(attach_file),
    })
  }

  /// The next message waiting, none where none is.
  pub fn take_message(&self) -> Option<GameEndpointMessage> {
    self.messages.try_recv().ok()
  }

  /// Writes `response` to whoever drives the game; nobody hears it while nobody does.
  pub fn answer(&self, response: &GameResponse) {
    self.write_line(response);
  }

  /// Writes `event` to whoever drives the game.
  pub fn announce(&self, event: &GameEvent) {
    self.write_line(event);
  }

  /// Sends each request the bridge's `input` holds, as [`Self::forward_requests`] does, then that it ended.
  pub(crate) fn read_requests(input: impl BufRead, inbox: &GameEndpointInbox) {
    if Self::forward_requests(input, inbox) {
      inbox.deliver(GameEndpointMessage::Ended);
    }
  }

  /// Sends each request `input` holds, a line each, skipping a line that holds none, until it ends; answers whether the
  /// game still takes messages.
  pub(crate) fn forward_requests(input: impl BufRead, inbox: &GameEndpointInbox) -> bool {
    for line in input.lines() {
      let line: String = match line {
        Ok(line) => line,
        Err(error) => {
          log::warn!("Control endpoint cannot read its input: {error}");

          break;
        }
      };

      match GameRequest::parse(&line) {
        Some(request) => {
          if !inbox.deliver(GameEndpointMessage::Request(request)) {
            return false;
          }
        }
        None if line.trim().is_empty() => {}
        None => log::warn!("Control endpoint skips a line that is no request: {line}"),
      }
    }

    true
  }

  /// The token line `stream` sends within `wait` of now, read a byte at a time so nothing after it is taken; none where
  /// the whole line does not come in time, runs past [`Self::LONGEST_TOKEN`] bytes, or is no text. A client trickling
  /// bytes holds the listener no longer than a silent one.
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

  /// Takes connections one at a time while the game takes messages: one whose first line is `token` drives the game,
  /// its answers going to it, until it leaves, which the game is told.
  fn serve_attached(listener: &TcpListener, token: &str, inbox: &GameEndpointInbox, output: &GameEndpointOutput) {
    for stream in listener.incoming() {
      let mut stream: TcpStream = match stream {
        Ok(stream) => stream,
        Err(error) => {
          log::warn!("Control endpoint cannot take a connection: {error}");

          continue;
        }
      };

      if Self::read_token(&mut stream, Self::TOKEN_WAIT).as_deref() != Some(token) {
        log::warn!("Control endpoint turned away a connection without this run's token");

        continue;
      }

      let Ok(writer) = stream.try_clone() else {
        continue;
      };

      if stream.set_read_timeout(None).is_err() {
        continue;
      }

      log::info!("A bridge attached to the control endpoint");
      *output.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(writer));

      let is_open: bool = Self::forward_requests(BufReader::new(stream), inbox);

      *output.lock().unwrap_or_else(PoisonError::into_inner) = None;
      log::info!("The bridge left the control endpoint");

      if !is_open || !inbox.deliver(GameEndpointMessage::Left) {
        return;
      }
    }
  }

  fn write_line(&self, message: &impl Serialize) {
    let line: String = match serde_json::to_string(message) {
      Ok(line) => line,
      Err(error) => {
        log::error!("Control endpoint cannot write an answer: {error}");

        return;
      }
    };
    let mut output = self.output.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(writer) = output.as_mut() else {
      return;
    };

    if let Err(error) = writeln!(writer, "{line}").and_then(|()| writer.flush()) {
      log::warn!("Control endpoint's output is closed: {error}");
    }
  }
}

impl Drop for GameEndpoint {
  fn drop(&mut self) {
    if let Some(file) = &self.attach_file
      && let Err(error) = fs::remove_file(file)
    {
      log::warn!("The attach file '{}' was not removed: {error}", file.display());
    }
  }
}
