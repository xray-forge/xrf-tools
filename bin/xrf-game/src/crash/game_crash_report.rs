use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use xrf_logging::LogTimestamp;

/// Why and where a run ended: the error it ended with, the first panic logged (its thread, place, message and
/// backtrace) and the run's identity. Formats in full for the crash report's file, and cut for the dialog.
#[derive(Clone, Debug)]
pub struct GameCrashReport {
  /// The error the run ended with; `None` for a panic that unwound out of it.
  pub error: Option<String>,
  /// The first panic of the process as logged, from any thread.
  pub panic: Option<String>,
  /// Game version.
  pub version: String,
  /// The process's arguments, its executable first.
  pub command_line: Vec<String>,
  /// Process id, as the run's log name holds it.
  pub process: u32,
  /// When the run ended.
  pub time: LogTimestamp,
  /// How long the process ran.
  pub uptime: Duration,
  /// The run's log file; `None` when the run logged to the console alone.
  pub log_file: Option<PathBuf>,
}

impl GameCrashReport {
  /// Dialog title.
  pub const TITLE: &'static str = "XRF stopped";

  /// Lines of the panic kept in the dialog: its first line and the start of its backtrace. The report holds the whole.
  pub const PANIC_LINES: usize = 16;

  /// Formats what the dialog says: why the run ended, the panic cut to [`Self::PANIC_LINES`], and where the full
  /// report is: `directory`, the report's own directory, or the log where none was written.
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

  /// Formats why the run ended, in one sentence.
  fn format_cause(&self) -> String {
    match (&self.error, &self.panic) {
      (Some(error), _) => format!("The game stopped: {error}"),
      (None, Some(_)) => String::from("The game stopped on a panic."),
      (None, None) => String::from("The game stopped for a reason it did not record."),
    }
  }

  /// Formats the command line as a shell would take it back, quoting arguments that hold spaces.
  fn format_command_line(&self) -> String {
    self
      .command_line
      .iter()
      .map(|argument| {
        if argument.contains(' ') {
          format!("\"{argument}\"")
        } else {
          argument.clone()
        }
      })
      .collect::<Vec<String>>()
      .join(" ")
  }
}

impl fmt::Display for GameCrashReport {
  /// Formats the report's file: the run's identity, why it ended, and the whole panic.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    writeln!(formatter, "XRF game crash report")?;
    writeln!(formatter)?;
    writeln!(formatter, "Time: {}", self.time)?;
    writeln!(formatter, "Uptime: {:.1?}", self.uptime)?;
    writeln!(formatter, "Version: {}", self.version)?;
    writeln!(formatter, "System: {} {}", std::env::consts::OS, std::env::consts::ARCH)?;
    writeln!(formatter, "Process: {}", self.process)?;
    writeln!(formatter, "Command line: {}", self.format_command_line())?;

    match &self.log_file {
      Some(file) => writeln!(formatter, "Log: {}", file.display())?,
      None => writeln!(formatter, "Log: none written")?,
    }

    write!(formatter, "\n{}\n", self.format_cause())?;

    if let Some(panic) = &self.panic {
      write!(formatter, "\n{panic}\n")?;
    }

    Ok(())
  }
}
