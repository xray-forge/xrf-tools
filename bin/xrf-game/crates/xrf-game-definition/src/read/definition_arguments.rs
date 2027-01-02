use xrf_definition::DefinitionNames;
use xrf_game_expression::ExpressionScope;
use xrf_ltx::LtxValue;

use crate::read::definition_argument_issue::DefinitionArgumentIssue;
use crate::read::definition_field_issue::DefinitionFieldIssue;
use crate::read::definition_fields::DefinitionFields;
use crate::read::definition_part::DefinitionPart;
use crate::schema::definition_field_schema::DefinitionFieldSchema;

/// Arguments of a call, written in the order of the fields they fill.
#[derive(Clone, Copy, Debug)]
pub struct DefinitionArguments<'a> {
  pub texts: &'a [&'a str],
}

impl DefinitionArguments<'_> {
  /// Reads the arguments into `T` as [`DefinitionFields::read_in`] does. Each may read a parameter of `scope`.
  ///
  /// # Errors
  ///
  /// Returns every problem found, in the order of the arguments.
  pub fn read<T: DefinitionPart>(
    self,
    names: &DefinitionNames,
    scope: Option<ExpressionScope<'_>>,
  ) -> Result<T, Vec<DefinitionArgumentIssue>> {
    let fields: &[DefinitionFieldSchema] = &T::describe().fields;

    if self.texts.len() > fields.len() {
      return Err(vec![DefinitionArgumentIssue {
        argument: fields.len(),
        message: String::from("takes no more arguments"),
      }]);
    }

    let written: DefinitionFields = fields
      .iter()
      .zip(self.texts)
      .map(|(field, text)| (String::from(field.name), LtxValue::Text(String::from(*text))))
      .collect();

    written.read_scoped(names, scope, true).map_err(|issues| {
      let mut problems: Vec<DefinitionArgumentIssue> = issues
        .into_iter()
        .map(|DefinitionFieldIssue { path, message }| DefinitionArgumentIssue {
          argument: fields.iter().position(|field| field.name == path).unwrap_or_default(),
          message: format!("argument '{path}': {message}"),
        })
        .collect();

      problems.sort_by_key(|problem| problem.argument);

      problems
    })
  }
}
