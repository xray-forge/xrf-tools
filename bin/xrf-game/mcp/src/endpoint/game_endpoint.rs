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

/// Game side of the control endpoint: a thread reads request lines into a channel the game drains between frames, and
/// answers go to the driver's stream a line each. Started by the bridge (`start`), it uses standard input and output,
/// and input ending quits the game, so a dead bridge never leaves a game holding its executable. Started by hand
/// (`listen`), it listens on a loopback port and writes `GameAttach` to the game folder, removed on exit; a
/// connection's first line must be the run's token, one connection drives at a time, and leaving quits nothing.
pub struct GameEndpoint {
  messages: Receiver<GameEndpointMessage>,
  output: GameEndpointOutput,
  /// Attach file this endpoint wrote, removed on drop.
  attach_file: Option<PathBuf>,
}

impl GameEndpoint {
  /// Time a connection gets to send its whole token line, however slowly.
  pub(crate) const TOKEN_WAIT: Duration = Duration::from_secs(5);

  /// Maximum token line length in bytes; tokens are 32 hex digits.
  const LONGEST_TOKEN: usize = 64;

  /// Starts reading standard input, waking the game through `waker` for each request.
  ///
  /// # Errors
  ///
  /// Returns an error when the reader thread cannot start.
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

  /// Listens on a loopback port and writes `directory`'s `attach.json` for the game showing `level`, waking the game
  /// through `waker` for each request.
  ///
  /// # Errors
  ///
  /// Returns an error when the port, attach file or listener thread fails.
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

  /// Takes the next waiting message, if any.
  pub fn take_message(&self) -> Option<GameEndpointMessage> {
    self.messages.try_recv().ok()
  }

  /// Writes `response` to the current driver; dropped when nobody drives.
  pub fn answer(&self, response: &GameResponse) {
    self.write_line(response);
  }

  /// Writes `event` to the current driver.
  pub fn announce(&self, event: &GameEvent) {
    self.write_line(event);
  }

  /// Forwards the bridge `input`'s requests as [`Self::forward_requests`] does, then reports its end.
  pub(crate) fn read_requests(input: impl BufRead, inbox: &GameEndpointInbox) {
    if Self::forward_requests(input, inbox) {
      inbox.deliver(GameEndpointMessage::Ended);
    }
  }

  /// Forwards each request line of `input` until it ends, skipping non-request lines; returns whether the game still
  /// takes messages.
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

  /// Reads `stream`'s token line within `wait`, byte by byte so nothing after it is consumed. Returns `None` when it is
  /// late, longer than [`Self::LONGEST_TOKEN`] bytes or not text, so slow clients hold the listener no longer than
  /// silent ones.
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

  /// Accepts one connection at a time while the game takes messages; a connection sending `token` drives the game until
  /// it leaves, which the game is told.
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
