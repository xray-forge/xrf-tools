use xrf_definition::DefinitionIssue;
use xrf_report::Finding;

use crate::verify::sound_check_rule::SoundCheckRule;

/// Fault of the definitions, those of the further roots among them.
pub(crate) struct SoundDefinitionFault {
  pub(crate) finding: Finding,
  /// Text by which the same fault is recognised wherever it is found.
  pub(crate) identity: String,
}

impl SoundDefinitionFault {
  /// Creates the fault of a broken `rule` at `place`. The `detail` after its `statement` may differ from one tree to
  /// another.
  pub(crate) fn new(rule: SoundCheckRule, place: String, statement: String, detail: &str) -> Self {
    Self {
      finding: rule.report(format!("{statement}{detail}")).with_subject(Some(place)),
      identity: statement,
    }
  }

  /// Creates the fault of an `issue` at `place`, where alone it is the same.
  pub(crate) fn of_issue(issue: &DefinitionIssue, place: String) -> Self {
    Self {
      identity: format!("{place}: {}", issue.describe()),
      finding: SoundCheckRule::report_issue(issue, place),
    }
  }
}
