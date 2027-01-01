use xrf_model_definition::ModelSchemas;
use xrf_report::Finding;

use crate::verify::definition_scope::DefinitionScope;
use crate::verify::model_definitions::ModelDefinitions;
use crate::verify::model_rule::ModelRule;

/// Check that the definition files are where the game looks for them.
pub(crate) struct PlaceCheck;

impl PlaceCheck {
  /// Reports the definition files of `scope` that the game does not read.
  pub(crate) fn check(definitions: &ModelDefinitions, scope: &DefinitionScope<'_>, findings: &mut Vec<Finding>) {
    for file in definitions.list_unread().iter().filter(|it| scope.covers_file(it)) {
      findings.push(
        ModelRule::UnreadDefinition
          .report(format!(
            "the game reads the definitions of models under {} alone",
            ModelSchemas::DIRECTORY
          ))
          .with_subject(Some(file.clone())),
      );
    }
  }
}
