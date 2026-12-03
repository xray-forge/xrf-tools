use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};

use crate::bridge::game_line::GameLine;
use crate::wire::game_event::GameEvent;
use crate::wire::game_request::GameRequest;
use crate::wire::game_request_kind::GameRequestKind;
use crate::wire::game_response::GameResponse;

/// Line protocol with one game over any transport, a child's standard streams or an attached socket: requests are
/// written a line each, and a reader thread turns lines into answers and events. Request ids carry a per-channel
/// prefix, so late answers to another bridge's requests are never mistaken for this channel's.
pub(crate) struct GameChannel {
  /// Request writer; `None` once closed.
  input: Option<Box<dyn Write + Send>>,
  /// Game lines from the reader thread.
  lines: Receiver<GameLine>,
  /// Prefix of every request id on this channel.
  prefix: String,
  /// Number of the next request id.
  next_id: u64,
}

impl GameChannel {
  /// Creates the protocol over request `input` and answer and event `output`, read on thread `name`.
  ///
  /// # Errors
  ///
  /// Returns an error when the reader thread cannot start.
  pub(crate) fn new(input: Box<dyn Write + Send>, output: impl Read + Send + 'static, name: &str) -> XrfResult<Self> {
    let (sender, lines) = mpsc::channel::<GameLine>();

    thread::Builder::new()
      .name(name.to_owned())
      .spawn(move || Self::read_lines(BufReader::new(output), &sender))?;

    Ok(Self {
      input: Some(input),
      lines,
      prefix: uuid::Uuid::new_v4().simple().to_string()[..8].to_owned(),
      next_id: 1,
    })
  }

  /// Returns the next request id: prefix plus number.
  pub(crate) fn get_next_id(&self) -> String {
    format!("{}-{}", self.prefix, self.next_id)
  }

  /// Waits for the game's ready line, returning the level shown; `None` with no game started.
  ///
  /// # Errors
  ///
  /// Returns an error when the output closes first or `timeout` passes.
  pub(crate) fn wait_ready(&mut self, timeout: Duration) -> XrfResult<Option<String>> {
    let deadline: Instant = Instant::now() + timeout;

    loop {
      match self.receive(deadline)? {
        GameLine::Event(GameEvent::Ready { level }) => return Ok(level),
        GameLine::Response(_) => {}
      }
    }
  }

  /// Sends a request and waits up to `timeout` for its answer, skipping other lines.
  ///
  /// # Errors
  ///
  /// Returns an error when the input or output is closed or `timeout` passes.
  pub(crate) fn request(&mut self, kind: GameRequestKind, timeout: Duration) -> XrfResult<GameResponse> {
    let id: String = self.get_next_id();

    self.next_id += 1;

    let line: String = serde_json::to_string(&GameRequest { id: id.clone(), kind })
      .map_err(|error| XrfError::new_io_error(error.to_string(), ErrorKind::InvalidData))?;
    let input: &mut Box<dyn Write + Send> = self
      .input
      .as_mut()
      .ok_or_else(|| XrfError::new_io_error("the game's input is closed", ErrorKind::BrokenPipe))?;

    writeln!(input, "{line}").and_then(|()| input.flush())?;

    let deadline: Instant = Instant::now() + timeout;

    loop {
      if let GameLine::Response(response) = self.receive(deadline)?
        && response.id == id
      {
        return Ok(response);
      }
    }
  }

  /// Closes the game's input: a child treats it as quit, an attached game as the bridge leaving.
  pub(crate) fn close_input(&mut self) {
    drop(self.input.take());
  }

  /// Returns the next line before `deadline`.
  ///
  /// # Errors
  ///
  /// Returns an error on timeout or closed output.
  fn receive(&mut self, deadline: Instant) -> XrfResult<GameLine> {
    match self
      .lines
      .recv_timeout(deadline.saturating_duration_since(Instant::now()))
    {
      Ok(line) => Ok(line),
      Err(RecvTimeoutError::Timeout) => Err(XrfError::new_io_error(
        "the game did not answer in time",
        ErrorKind::TimedOut,
      )),
      Err(RecvTimeoutError::Disconnected) => Err(XrfError::new_io_error(
        "the game is gone: its output closed",
        ErrorKind::BrokenPipe,
      )),
    }
  }

  /// Sends each parseable line of `output` to `sender` until the output ends or the receiver is gone.
  fn read_lines(output: impl BufRead, sender: &Sender<GameLine>) {
    for line in output.lines().map_while(Result::ok) {
      if let Some(line) = GameLine::parse(&line)
        && sender.send(line).is_err()
      {
        return;
      }
    }
  }
}
