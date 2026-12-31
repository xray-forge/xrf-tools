use xrf_definition::DefinitionIssue;
use xrf_report::{Finding, RuleId, Severity};

/// Rule that a sound or a definition breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SoundCheckRule {
  /// A file does not decode to its end.
  UnreadableFile,
  /// Another file of the tree plays under the same name of X-Ray's.
  DuplicateFile,
  /// A definition names a file that is not there.
  MissingFile,
  /// A rule names a sound or a directory that is not there.
  UnusedRule,
  /// Two rules fit a sound equally well and give it different settings.
  RuleTie,
  /// A definition is refused, so none was compared with the files.
  UncheckedDefinitions,
}

impl SoundCheckRule {
  /// Rule of an issue that the reader of the definitions finds.
  const DEFINITION: &'static str = "sound.definition";

  /// Creates the finding that a file or a definition breaks the rule, without its place.
  pub(crate) fn report(self, message: impl Into<String>) -> Finding {
    let create = if self.is_failure() {
      Finding::failure
    } else {
      Finding::warning
    };

    create(RuleId::of_static(self.get_id()), None, message)
  }

  /// Creates the finding of an issue in the definition at `place`.
  pub(crate) fn report_issue(issue: &DefinitionIssue, place: String) -> Finding {
    let create = match issue.severity {
      Severity::Failure => Finding::failure,
      Severity::Warning => Finding::warning,
    };

    create(RuleId::of_static(Self::DEFINITION), Some(place), issue.describe())
  }

  /// Returns whether the game cannot play a sound for it, or not whole. The rest is a likely mistake.
  fn is_failure(self) -> bool {
    match self {
      Self::UnreadableFile | Self::MissingFile => true,
      Self::DuplicateFile | Self::UnusedRule | Self::RuleTie | Self::UncheckedDefinitions => false,
    }
  }

  fn get_id(self) -> &'static str {
    match self {
      Self::UnreadableFile => "sound.unreadable",
      Self::DuplicateFile => "sound.duplicate",
      Self::MissingFile => "sound.missing-file",
      Self::UnusedRule => "sound.unused-rule",
      Self::RuleTie => "sound.rule-tie",
      Self::UncheckedDefinitions => "sound.unchecked-definitions",
    }
  }
}
