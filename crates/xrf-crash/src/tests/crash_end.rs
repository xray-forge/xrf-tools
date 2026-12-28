use crate::deliberate_crash::DeliberateCrash;

/// Way the tested program ends.
#[derive(Clone, Copy, Debug)]
pub(super) enum CrashEnd {
  /// Exit with nothing asked of the monitor.
  Exit,
  /// Exit after a dump it asked for and a message.
  Dump,
  /// Crash after every dump it may ask for.
  DumpsAndCrash,
  /// Exit after asking for a dump that cannot be written, and a message.
  FailedDump,
  /// Exit after the monitor hung on a message and ended.
  HangingMonitor,
  Crash(DeliberateCrash),
}

impl CrashEnd {
  /// Finds the end that `text` names in its debug format.
  pub(super) fn find(text: &str) -> Self {
    [
      Self::Exit,
      Self::Dump,
      Self::DumpsAndCrash,
      Self::FailedDump,
      Self::HangingMonitor,
    ]
    .into_iter()
    .chain(DeliberateCrash::ALL.map(Self::Crash))
    .find(|end| format!("{end:?}") == text)
    .expect("a listed end")
  }
}
