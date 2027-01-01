use crate::output_verbosity::OutputVerbosity;

/// Kind of a workflow message, which alone decides how it is rendered.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum OutputKind {
  /// Title of the messages that follow.
  Heading,
  /// Good outcome of a run, a check or one of its items.
  Success,
  /// Problem that needs attention, muted when silent.
  Warning,
  /// Bad outcome of a run, a check or one of its items.
  Failure,
  /// Plain message.
  Info,
  /// Error, or a finding that fails its check.
  Error,
  /// Detail shown only on request.
  Verbose,
}

impl OutputKind {
  /// Returns whether a message of this kind reaches the sink at `verbosity`.
  pub const fn is_visible_at(self, verbosity: OutputVerbosity) -> bool {
    match self {
      Self::Error | Self::Failure => true,
      Self::Verbose => matches!(verbosity, OutputVerbosity::Verbose),
      Self::Heading | Self::Success | Self::Warning | Self::Info => !matches!(verbosity, OutputVerbosity::Silent),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::OutputKind;
  use crate::output_verbosity::OutputVerbosity;

  #[test]
  fn renders_failures_at_every_verbosity() {
    for verbosity in [
      OutputVerbosity::Silent,
      OutputVerbosity::Normal,
      OutputVerbosity::Verbose,
    ] {
      assert!(OutputKind::Error.is_visible_at(verbosity));
      assert!(OutputKind::Failure.is_visible_at(verbosity));
    }
  }

  #[test]
  fn mutes_chatter_when_silent() {
    for kind in [
      OutputKind::Heading,
      OutputKind::Success,
      OutputKind::Warning,
      OutputKind::Info,
      OutputKind::Verbose,
    ] {
      assert!(!kind.is_visible_at(OutputVerbosity::Silent));
    }
  }

  #[test]
  fn renders_detail_only_when_asked_for() {
    assert!(!OutputKind::Verbose.is_visible_at(OutputVerbosity::Normal));
    assert!(OutputKind::Verbose.is_visible_at(OutputVerbosity::Verbose));
    assert!(OutputKind::Info.is_visible_at(OutputVerbosity::Normal));
  }
}
