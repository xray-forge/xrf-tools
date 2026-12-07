use std::backtrace::Backtrace;
use std::fmt;

use crate::panic::log_backtrace_frame::LogBacktraceFrame;

/// Panic backtrace trimmed to the panicking code's frames, with std's handling and thread-start frames cut and counted,
/// and runs of std frames between the code's own counted in place. Without symbols every frame is kept with its address.
#[derive(Clone, Debug)]
pub struct LogBacktrace {
  /// Every frame std wrote, top first.
  frames: Vec<LogBacktraceFrame>,
  /// Number of panic-handling frames above the shown ones.
  handling: usize,
  /// Number of thread-start frames below the shown ones.
  start: usize,
  /// Whether no frame is the program's own, so none is cut.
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
      Self::of_text(&format!("{backtrace:#}"))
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

  /// Counts the top frames to cut: everything above std's panic handling, which is the capture and the hook that asked
  /// for it whatever their names, then the handling and the std frames it ran from, down to the panicking code.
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
        "Backtrace (no frame of the {} named as the program's own, as in a build without symbols; every frame kept):",
        self.frames.len()
      )?;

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

    // Std's frames between the program's own, such as `catch_unwind` or a closure's `call_once`, say nothing of the
    // panic, so a run of them is counted instead.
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
