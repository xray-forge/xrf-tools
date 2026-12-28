use std::fmt;
use std::path::{Path, PathBuf};

use xrf_game_presentation::GameRunReport;
use xrf_logging::LogTimestamp;

/// Reason and place a run ended: its error, the first panic logged (thread, place, message and backtrace) and the run's
/// context. It formats in full for the report's file and shortened for the dialog.
#[derive(Clone, Debug)]
pub struct GameCrashReport {
  /// Error the run ended with; `None` for a panic.
  pub error: Option<String>,
  /// First panic of the process as logged, from any thread.
  pub panic: Option<String>,
  /// Report of the run's context: its build, machine, launch, game, settings and files.
  pub run: GameRunReport,
  /// Process id, also part of the run's log name.
  pub process: u32,
  /// Time the run ended.
  pub time: LogTimestamp,
  /// The run's log file; `None` when the run logged to the console alone.
  pub log_file: Option<PathBuf>,
}

impl GameCrashReport {
  /// Dialog title.
  pub const TITLE: &'static str = "XRF stopped";

  /// Lines of the panic shown in the dialog: its message and the start of its backtrace. The report holds all of them.
  pub const PANIC_LINES: usize = 16;

  /// Formats the dialog's text: the reason, the panic cut to [`Self::PANIC_LINES`], and the place of the full report,
  /// which is `directory`, or the log when no report was written.
  pub fn format_summary(&self, directory: Option<&Path>) -> String {
    let mut text: String = self.format_cause();

    if let Some(panic) = &self.panic {
      let lines: Vec<&str> = panic.lines().collect();

      text.push_str("\n\n");
      text.push_str(&lines[..lines.len().min(Self::PANIC_LINES)].join("\n"));

      if lines.len() > Self::PANIC_LINES {
        text.push_str(&format!("\n    ... {} more lines", lines.len() - Self::PANIC_LINES));
      }
    }

    match (directory, &self.log_file) {
      (Some(directory), _) => text.push_str(&format!(
        "\n\nThe crash report, with a copy of the log, is in:\n{}",
        directory.display()
      )),
      (None, Some(file)) => text.push_str(&format!("\n\nThe log holds the full report:\n{}", file.display())),
      (None, None) => text.push_str("\n\nNo log file was written."),
    }

    text
  }

  /// Formats the reason the run ended, in one sentence.
  fn format_cause(&self) -> String {
    match (&self.error, &self.panic) {
      (Some(error), _) => format!("The game stopped: {error}"),
      (None, Some(_)) => String::from("The game stopped on a panic."),
      (None, None) => String::from("The game stopped for a reason it did not record."),
    }
  }
}

impl fmt::Display for GameCrashReport {
  /// Formats the report's file: the reason the run ended, its context, and the whole panic.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    writeln!(formatter, "XRF game crash report")?;
    writeln!(formatter)?;
    writeln!(formatter, "Time: {}", self.time)?;
    writeln!(formatter, "{}", self.format_cause())?;
    write!(formatter, "\n{}", self.run)?;

    if let Some(panic) = &self.panic {
      write!(formatter, "\n{panic}\n")?;
    }

    Ok(())
  }
}
