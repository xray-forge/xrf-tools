use crate::issue::definition_issues::DefinitionIssues;
use crate::names::definition_reference_use::DefinitionReferenceUse;

/// Result of checking one definition.
#[derive(Clone, Debug, Default)]
pub(crate) struct DefinitionCheck {
  pub(crate) issues: DefinitionIssues,
  /// References to other definitions, for [`DefinitionTree::check_references`](crate::DefinitionTree::check_references).
  pub(crate) references: Vec<DefinitionReferenceUse>,
}
