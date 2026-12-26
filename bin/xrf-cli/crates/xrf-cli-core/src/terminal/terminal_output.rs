use std::fmt::Display;

use colored::Colorize;
use xrf_output::{Output, OutputKind};

use crate::terminal::terminal_stream::TerminalStream;

/// Terminal sink of the CLI's output, which chooses each message's stream and colour.
///
/// [`xrf_output::OutputOptions`] decides whether a message is visible.
pub(crate) struct TerminalOutput {
  is_stdout_available: bool,
}

impl TerminalOutput {
  /// Creates a sink that writes everything to stderr unless `is_stdout_available`.
  pub(crate) const fn new(is_stdout_available: bool) -> Self {
    Self { is_stdout_available }
  }

  /// Returns the stream of a message kind.
  ///
  /// Results go to stdout so they can be piped, and messages about the run go to stderr. When a JSON report takes
  /// stdout, results go to stderr too, since any other byte would corrupt the document.
  const fn stream_of(&self, kind: OutputKind) -> TerminalStream {
    match kind {
      OutputKind::Heading | OutputKind::Success | OutputKind::Info | OutputKind::Verbose => {
        if self.is_stdout_available {
          TerminalStream::Stdout
        } else {
          TerminalStream::Stderr
        }
      }
      OutputKind::Warning | OutputKind::Failure | OutputKind::Error => TerminalStream::Stderr,
    }
  }

  #[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "the terminal sink is where `xrf-output` reaches the process's streams"
  )]
  fn write_line(&self, kind: OutputKind, message: &dyn Display) {
    match self.stream_of(kind) {
      TerminalStream::Stdout => println!("{message}"),
      TerminalStream::Stderr => eprintln!("{message}"),
    }
  }
}

impl Output for TerminalOutput {
  fn write(&self, kind: OutputKind, message: &dyn Display) {
    match kind {
      OutputKind::Heading | OutputKind::Success => self.write_line(kind, &message.to_string().green()),
      OutputKind::Warning => self.write_line(kind, &message.to_string().yellow()),
      OutputKind::Failure => self.write_line(kind, &message.to_string().red()),
      OutputKind::Info | OutputKind::Verbose | OutputKind::Error => self.write_line(kind, message),
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_output::OutputKind;

  use super::TerminalOutput;
  use crate::terminal::terminal_stream::TerminalStream;

  const RESULT_CHANNELS: [OutputKind; 4] = [
    OutputKind::Heading,
    OutputKind::Success,
    OutputKind::Info,
    OutputKind::Verbose,
  ];

  const RUN_CHANNELS: [OutputKind; 3] = [OutputKind::Warning, OutputKind::Failure, OutputKind::Error];

  #[test]
  fn pipes_results_through_stdout_when_it_is_free() {
    let output: TerminalOutput = TerminalOutput::new(true);

    for kind in RESULT_CHANNELS {
      assert_eq!(output.stream_of(kind), TerminalStream::Stdout, "{kind:?}");
    }
  }

  #[test]
  fn keeps_the_account_of_the_run_off_stdout() {
    for is_stdout_available in [true, false] {
      let output: TerminalOutput = TerminalOutput::new(is_stdout_available);

      for kind in RUN_CHANNELS {
        assert_eq!(output.stream_of(kind), TerminalStream::Stderr, "{kind:?}");
      }
    }
  }

  #[test]
  fn leaves_stdout_to_the_document_when_json_was_asked_for() {
    let output: TerminalOutput = TerminalOutput::new(false);

    for kind in RESULT_CHANNELS {
      assert_eq!(output.stream_of(kind), TerminalStream::Stderr, "{kind:?}");
    }
  }
}
