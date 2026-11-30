use std::backtrace::Backtrace;
use std::fmt;

use crate::panic::log_backtrace_frame::LogBacktraceFrame;

/// A backtrace as a panic's record shows it: the frames of the code that panicked, std's frames handling the panic
/// above them and starting the thread below them cut and counted, each frame as std writes it. Where no frame is named
/// as the program's own, as in a build without symbols, nothing tells the code's frames from std's and the system's,
/// so every frame is kept, each with its address, and the record says why.
#[derive(Clone, Debug)]
pub struct LogBacktrace {
  /// Every frame std wrote, top first.
  frames: Vec<LogBacktraceFrame>,
  /// How many frames above the shown ones handled the panic.
  handling: usize,
  /// How many frames below the shown ones started the thread.
  start: usize,
  /// Whether no frame is named as the program's own, so none is cut.
  is_unresolved: bool,
  /// What std wrote where it captured no frame, as `unsupported backtrace`.
  unread: Option<String>,
}

impl LogBacktrace {
  /// The calling thread's backtrace, captured whatever `RUST_BACKTRACE` says. It resolves every symbol, which takes
  /// tens to hundreds of milliseconds on Windows the first time, loading the debug information: a cost paid on a panic
  /// alone. Where no frame is named as the program's own it is written again in std's full format, which gives each
  /// frame's address, so the build's symbols, kept apart, can still name them.
  pub fn capture() -> Self {
    let backtrace: Backtrace = Backtrace::force_capture();
    let shown: Self = Self::of_text(&backtrace.to_string());

    if shown.is_unresolved {
      Self::of_text(&format!("{backtrace:#}"))
    } else {
      shown
    }
  }

  /// The backtrace std wrote as `text`, its frames numbered as it numbers them.
  pub fn of_text(text: &str) -> Self {
    let mut frames: Vec<LogBacktraceFrame> = Vec::new();

    for line in text.lines() {
      if let Some(symbol) = Self::read_numbered(line) {
        frames.push(LogBacktraceFrame::new(line, symbol));
      } else if let Some(frame) = frames.last_mut()
        && !line.trim().is_empty()
      {
        frame.push_line(line);
      }
    }

    if frames.is_empty() {
      return Self {
        frames,
        handling: 0,
        start: 0,
        is_unresolved: false,
        unread: Some(text.trim().to_owned()),
      };
    }

    if !frames.iter().any(LogBacktraceFrame::is_own) {
      return Self {
        frames,
        handling: 0,
        start: 0,
        is_unresolved: true,
        unread: None,
      };
    }

    let handling: usize = Self::count_handling(&frames);
    let start: usize = Self::count_start(&frames[handling..]);

    Self {
      frames,
      handling,
      start,
      is_unresolved: false,
      unread: None,
    }
  }

  /// How many frames the top cut takes: std's and the logger's own down to the panic's handling, then std's below it,
  /// as `Result::expect`, until the first frame of the code that panicked.
  fn count_handling(frames: &[LogBacktraceFrame]) -> usize {
    let mut is_handled: bool = false;

    frames
      .iter()
      .take_while(|frame| {
        let is_cut: bool = frame.is_std() || (!is_handled && frame.is_logger());

        is_handled |= frame.is_handling();
        is_cut
      })
      .count()
  }

  /// How many frames the bottom cut takes of `frames`, those below the handling: the frame std starts the thread's
  /// code below, every frame under it and std's just above it; where no frame is marked so, the system's frames at the
  /// bottom.
  fn count_start(frames: &[LogBacktraceFrame]) -> usize {
    let below: usize = match frames.iter().position(LogBacktraceFrame::is_start) {
      Some(index) => frames.len() - index,
      None => {
        return frames.iter().rev().take_while(|frame| frame.is_system()).count();
      }
    };

    below
      + frames[..frames.len() - below]
        .iter()
        .rev()
        .take_while(|frame| frame.is_std())
        .count()
  }

  /// The function a numbered line of std's names, as `xrf_game::main` in `  12: xrf_game::main`.
  fn read_numbered(line: &str) -> Option<&str> {
    let (number, symbol) = line.trim_start().split_once(": ")?;

    (!number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())).then_some(symbol.trim())
  }
}

impl fmt::Display for LogBacktrace {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    if let Some(unread) = &self.unread {
      return write!(formatter, "No backtrace: {unread}");
    }

    if self.is_unresolved {
      write!(
        formatter,
        "Backtrace (no frame of the {} named as the program's own, as in a build without symbols; every frame kept):",
        self.frames.len()
      )?;
    } else {
      write!(
        formatter,
        "Backtrace ({} frames of the panic's handling and {} of the thread's start left out):",
        self.handling, self.start
      )?;
    }

    for frame in &self.frames[self.handling..self.frames.len() - self.start] {
      write!(formatter, "\n{}", frame.get_text())?;
    }

    Ok(())
  }
}
