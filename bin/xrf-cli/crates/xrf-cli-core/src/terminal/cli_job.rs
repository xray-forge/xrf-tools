use std::io::IsTerminal;
use std::sync::Arc;
use std::time::Duration;

use xrf_job::JobHandle;
use xrf_output::OutputOptions;

use crate::terminal::TerminalProgressSink;

/// Job of a long command, which reports progress to the terminal and is never cancelled.
///
/// The CLI installs no signal handler, so the handle only reports.
pub struct CliJob;

impl CliJob {
  /// Interval between progress lines; a shorter one would bury the command's other output.
  const PROGRESS_INTERVAL: Duration = Duration::from_secs(2);

  /// Creates a job that reports progress on stderr at the verbosity of `output`, or nowhere when stderr is no terminal.
  ///
  /// A redirected stderr is a log, where progress lines are noise and make two identical runs differ.
  pub fn for_output(output: &OutputOptions) -> JobHandle {
    if !std::io::stderr().is_terminal() {
      return JobHandle::inert();
    }

    JobHandle::with_interval(Arc::new(TerminalProgressSink::new(output)), Self::PROGRESS_INTERVAL)
  }
}
