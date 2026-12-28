use std::fmt;
use std::path::Path;

use xrf_logging::LogTimestamp;

use crate::crash::game_crash_cause::GameCrashCause;
use crate::crash::game_crash_context::GameCrashContext;
use crate::crash::game_crash_reports::GameCrashReports;

/// Crash report of a run. It formats in full for the report's file and shortened for the dialog.
#[derive(Clone, Debug)]
pub struct GameCrashReport {
  pub cause: GameCrashCause,
  /// First panic of the process as logged, from any thread, even one the run went on after.
  pub panic: Option<String>,
  pub context: GameCrashContext,
  /// Time of the run's dump, or of the report without one.
  pub time: LogTimestamp,
  /// Reason a dump that was asked for is missing.
  pub dump_error: Option<String>,
}

impl GameCrashReport {
  /// Dialog title.
  pub const TITLE: &'static str = "XRF stopped";

  /// Lines of the panic shown in the dialog: its message and the start of its backtrace. The report holds all of them.
  pub const PANIC_LINES: usize = 16;

  /// Returns the number that tells the report's directory from others of its second, if its kind needs one.
  pub(crate) fn get_number(&self) -> Option<usize> {
    match &self.cause {
      GameCrashCause::GpuLost(loss) => Some(loss.number),
      _ => None,
    }
  }

  /// Returns the extension of the report's directory, which tells its kind; `None` for the run's end.
  pub(crate) fn get_extension(&self) -> Option<&'static str> {
    match self.cause {
      GameCrashCause::Frozen(_) => Some(GameCrashReports::FREEZE_EXTENSION),
      GameCrashCause::GpuLost(_) => Some(GameCrashReports::GPU_EXTENSION),
      GameCrashCause::Error(_) | GameCrashCause::Native(_) | GameCrashCause::Panic | GameCrashCause::Unexplained => {
        None
      }
    }
  }

  /// Formats the dialog's text: the reason, the panic cut to [`Self::PANIC_LINES`], and the place of the full report,
  /// which is `directory`, or else the run's log.
  pub fn format_summary(&self, directory: Option<&Path>) -> String {
    let mut text: String = self.cause.to_string();

    if let Some(panic) = &self.panic {
      let lines: Vec<&str> = panic.lines().collect();

      text.push_str("\n\n");
      text.push_str(&lines[..lines.len().min(Self::PANIC_LINES)].join("\n"));

      if lines.len() > Self::PANIC_LINES {
        text.push_str(&format!("\n    ... {} more lines", lines.len() - Self::PANIC_LINES));
      }
    }

    match (directory, &self.context.log_file) {
      (Some(directory), _) => text.push_str(&format!(
        "\n\nThe crash report, with a copy of the log, is in:\n{}",
        directory.display()
      )),
      (None, Some(file)) => text.push_str(&format!(
        "\n\nNo crash report could be saved. The log of the run is:\n{}",
        file.display()
      )),
      (None, None) => text.push_str("\n\nNo crash report and no log file could be saved."),
    }

    text
  }
}

impl fmt::Display for GameCrashReport {
  /// Formats the report's file: the reason the run ended, its context, and the whole panic.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    writeln!(formatter, "XRF game crash report")?;
    writeln!(formatter)?;
    writeln!(formatter, "Time: {}", self.time)?;
    writeln!(formatter, "{}", self.cause)?;

    if let Some(error) = &self.dump_error {
      writeln!(formatter, "No dump was saved: {error}")?;
    }

    write!(formatter, "\n{}", self.context.run)?;

    if let Some(panic) = &self.panic {
      // The run may have survived it, and stopped on a later one that only the log tells.
      write!(formatter, "\nFirst panic of the run:\n{panic}\n")?;
    }

    Ok(())
  }
}
