use std::backtrace::Backtrace;
use std::fmt;

use xrf_process::Process;

use crate::panic::log_backtrace_frame::LogBacktraceFrame;

/// Panic backtrace trimmed to the program's own frames.
///
/// The frames of std's panic handling and thread start are cut and counted, and runs of std frames in between are
/// counted in place. Without symbols every frame is kept with its address, beside the program's load address, so the
/// symbols of the same build can name the frames later.
#[derive(Clone, Debug)]
pub struct LogBacktrace {
  /// Every frame in the backtrace, top first.
  frames: Vec<LogBacktraceFrame>,
  /// Number of panic-handling frames above the shown ones.
  handling: usize,
  /// Number of thread-start frames below the shown ones.
  start: usize,
  /// Address the program was loaded at; `None` for a backtrace parsed from text.
  load_address: Option<usize>,
  /// Whether no frame is known to be the program's own, so none is cut.
  is_unresolved: bool,
  /// Text std wrote when it captured no frame, such as `unsupported backtrace`.
  unread: Option<String>,
}

impl LogBacktrace {
  /// Shortest run of std frames between the program's own that is counted rather than shown.
  const STD_RUN_CUT: usize = 2;

  /// Indent of a counted run, as std indents a frame's inlined symbols.
  const STD_RUN_INDENT: &'static str = "      ";

  /// Captures the calling thread's backtrace regardless of `RUST_BACKTRACE`. Resolving symbols can take hundreds of
  /// milliseconds on Windows the first time; without own frames it uses std's full format with addresses.
  pub fn capture() -> Self {
    let backtrace: Backtrace = Backtrace::force_capture();
    let shown: Self = Self::of_text(&backtrace.to_string());

    if shown.is_unresolved {
      Self::of_text(&format!("{backtrace:#}")).with_load_address(Process::get_current_load_address())
    } else {
      shown
    }
  }

  /// Parses a backtrace std wrote as `text`.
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
        load_address: None,
        is_unresolved: false,
        unread: Some(text.trim().to_owned()),
      };
    }

    if !frames.iter().any(LogBacktraceFrame::is_own) {
      return Self {
        frames,
        handling: 0,
        start: 0,
        load_address: None,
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
      load_address: None,
      is_unresolved: false,
      unread: None,
    }
  }

  /// Sets the address the program was loaded at, which is shown only when no frame has a name.
  pub(crate) fn with_load_address(mut self, address: usize) -> Self {
    self.load_address = Some(address);

    self
  }

  /// Counts the top frames to cut: the capture, the hook, std's panic handling and the std frames below it, down to the
  /// code that panicked.
  fn count_handling(frames: &[LogBacktraceFrame]) -> usize {
    let above: usize = frames.iter().position(LogBacktraceFrame::is_handling).unwrap_or(0);

    above + frames[above..].iter().take_while(|frame| frame.is_std()).count()
  }

  /// Counts the bottom frames to cut: the thread-start frame and everything below it, or the trailing system frames
  /// when unmarked.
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

  /// Returns the function a numbered std line names, such as `xrf_game::main` in `  12: xrf_game::main`.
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
        "Backtrace (no frame of the {} named as the program's own, as in a build without symbols; every frame kept",
        self.frames.len()
      )?;

      if let Some(address) = self.load_address {
        write!(formatter, "; program loaded at {address:#x}")?;
      }

      write!(formatter, "):")?;

      return self
        .frames
        .iter()
        .try_for_each(|frame| write!(formatter, "\n{}", frame.get_text()));
    }

    write!(
      formatter,
      "Backtrace ({} frames of the panic's handling and {} of the thread's start left out):",
      self.handling, self.start
    )?;

    let shown: &[LogBacktraceFrame] = &self.frames[self.handling..self.frames.len() - self.start];

    // A run of std frames between the program's own, such as `catch_unwind`, says nothing of the panic, so it is
    // counted.
    for run in shown.chunk_by(|first, second| first.is_std() == second.is_std()) {
      if run.len() >= Self::STD_RUN_CUT && run[0].is_std() {
        write!(
          formatter,
          "\n{}[{} std frames left out]",
          Self::STD_RUN_INDENT,
          run.len()
        )?;
      } else {
        run
          .iter()
          .try_for_each(|frame| write!(formatter, "\n{}", frame.get_text()))?;
      }
    }

    Ok(())
  }
}
