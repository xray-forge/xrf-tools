use std::fmt::Display;
use std::io::{self, ErrorKind, StderrLock, StdoutLock, Write};

use anstream::stream::{AsLockedWrite, RawStream};
use anstream::{AutoStream, ColorChoice};
use anstyle::{AnsiColor, Style};
use xrf_output::{Output, OutputKind};

use crate::terminal::terminal_stream::TerminalStream;

/// Terminal sink of the CLI's output, which chooses each message's stream and colour.
///
/// [`xrf_output::OutputOptions`] decides whether a message is visible. Each stream is coloured only when it is a
/// terminal itself. A message into a closed pipe is dropped.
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

  /// Returns the style of a message kind.
  const fn style_of(kind: OutputKind) -> Style {
    match kind {
      OutputKind::Heading | OutputKind::Success => AnsiColor::Green.on_default(),
      OutputKind::Warning => AnsiColor::Yellow.on_default(),
      OutputKind::Failure => AnsiColor::Red.on_default(),
      OutputKind::Info | OutputKind::Verbose | OutputKind::Error => Style::new(),
    }
  }

  /// Writes `message` to `stream` as one line, coloured as `choice` says, or drops it when the stream's reader is gone.
  ///
  /// # Panics
  ///
  /// Panics when the line cannot be written for another reason, such as a full disk, so no result is lost in silence.
  fn write_line(mut stream: impl RawStream + AsLockedWrite, choice: ColorChoice, style: Style, message: &dyn Display) {
    let written: io::Result<()> = if choice == ColorChoice::Never {
      // Past `AutoStream`, which also removes the control characters of the message itself.
      stream.write_all(format!("{message}\n").as_bytes())
    } else {
      AutoStream::new(stream, choice).write_all(format!("{style}{message}{style:#}\n").as_bytes())
    };

    match written {
      Ok(()) => {}
      // A reader may leave early, as `head` does, and the command still has to finish its work.
      Err(error) if error.kind() == ErrorKind::BrokenPipe => {}
      Err(error) => panic!("Failed to write a message: {error}"),
    }
  }
}

impl Output for TerminalOutput {
  fn write(&self, kind: OutputKind, message: &dyn Display) {
    let style: Style = Self::style_of(kind);

    match self.stream_of(kind) {
      TerminalStream::Stdout => {
        let stdout: StdoutLock<'_> = io::stdout().lock();
        let choice: ColorChoice = AutoStream::choice(&stdout);

        Self::write_line(stdout, choice, style, message);
      }
      TerminalStream::Stderr => {
        let stderr: StderrLock<'_> = io::stderr().lock();
        let choice: ColorChoice = AutoStream::choice(&stderr);

        Self::write_line(stderr, choice, style, message);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use std::io::{self, ErrorKind, Write};

  use anstream::ColorChoice;
  use anstyle::Style;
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

  struct FailingStream(ErrorKind);

  impl Write for FailingStream {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
      Err(io::Error::from(self.0))
    }

    fn flush(&mut self) -> io::Result<()> {
      Err(io::Error::from(self.0))
    }
  }

  fn render(kind: OutputKind, choice: ColorChoice, message: &str) -> Vec<u8> {
    let mut line: Vec<u8> = Vec::new();

    TerminalOutput::write_line(&mut line, choice, TerminalOutput::style_of(kind), &message);

    line
  }

  fn write_failing(error: ErrorKind) {
    let stream: Box<dyn Write> = Box::new(FailingStream(error));

    TerminalOutput::write_line(stream, ColorChoice::Never, Style::new(), &"message");
  }

  #[test]
  fn drops_a_message_into_a_closed_pipe() {
    write_failing(ErrorKind::BrokenPipe);
  }

  #[test]
  #[should_panic(expected = "Failed to write a message")]
  fn refuses_to_lose_a_message_to_a_full_disk() {
    write_failing(ErrorKind::StorageFull);
  }

  #[test]
  fn colours_a_line_and_resets_the_colour_before_its_end() {
    let line: Vec<u8> = render(OutputKind::Warning, ColorChoice::AlwaysAnsi, "message");

    assert_eq!(line, b"\x1b[33mmessage\x1b[0m\n");
  }

  #[test]
  fn writes_a_plain_kind_without_escape_codes() {
    let line: Vec<u8> = render(OutputKind::Info, ColorChoice::AlwaysAnsi, "message");

    assert_eq!(line, b"message\n");
  }

  #[test]
  fn keeps_every_character_of_a_message_without_colour() {
    let line: Vec<u8> = render(
      OutputKind::Warning,
      ColorChoice::Never,
      "name \x07\x1b]of a damaged file",
    );

    assert_eq!(line, b"name \x07\x1b]of a damaged file\n");
  }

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
