use std::sync::Arc;

use xrf_job::{JobProgress, ProgressSink};
use xrf_output::OutputOptions;

use crate::terminal::TerminalOutput;

/// Progress sink that writes each snapshot as one line on stderr.
///
/// Progress never goes to stdout, so it does not mix with piped output or a `--json` document, and `--silent` mutes it.
/// A line shows the deepest scope, prefixed by the scopes above it.
pub(crate) struct TerminalProgressSink {
  output: OutputOptions,
}

impl TerminalProgressSink {
  /// Creates a sink with the verbosity of `output` that writes to stderr regardless of where `output` writes.
  pub(crate) fn new(output: &OutputOptions) -> Self {
    Self {
      output: output.with_output(Arc::new(TerminalOutput::new(false))),
    }
  }
}

impl ProgressSink for TerminalProgressSink {
  fn report(&self, progress: &JobProgress) {
    let Some(deepest) = progress.scopes.last() else {
      return;
    };

    let path: String = progress
      .scopes
      .iter()
      .map(|scope| scope.id.as_str())
      .collect::<Vec<&str>>()
      .join(" / ");

    match deepest.total {
      Some(total) => xrf_output::info!(self.output, "{path}: {}/{}", deepest.completed, total),
      // A phase without a known total shows only its count.
      None => xrf_output::info!(self.output, "{path}: {}", deepest.completed),
    }
  }
}
