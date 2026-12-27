use std::sync::Arc;

use xrf_ltx::LtxValue;

use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::load::definition_names::DefinitionNames;
use crate::read::definition_argument_issue::DefinitionArgumentIssue;
use crate::read::definition_part::DefinitionPart;
use crate::read::definition_reader::DefinitionReader;
use crate::read::definition_reference_use::DefinitionReferenceUse;
use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_entry_field::DefinitionEntryField;
use crate::tree::definition_key::DefinitionKey;

/// Arguments of a call, written in the order of the fields they fill.
#[derive(Clone, Copy, Debug)]
pub struct DefinitionArguments<'a> {
  pub texts: &'a [&'a str],
}

impl DefinitionArguments<'_> {
  /// Reads the arguments into `T` as a definition's fields are read, with their bounds and defaults. A definition they
  /// name must be one of `names`.
  ///
  /// # Errors
  ///
  /// Returns every problem found, in the order of the arguments.
  pub fn read<T: DefinitionPart>(self, names: &DefinitionNames) -> Result<T, Vec<DefinitionArgumentIssue>> {
    let fields: &[DefinitionFieldSchema] = &T::describe().fields;

    if self.texts.len() > fields.len() {
      return Err(vec![DefinitionArgumentIssue {
        argument: fields.len(),
        message: String::from("takes no more arguments"),
      }]);
    }

    // No file holds a call, so its issues keep only the field, which gives the argument.
    let location: DefinitionLocation = DefinitionLocation {
      file: Arc::from(""),
      line: 1,
    };
    let key: DefinitionKey = DefinitionKey {
      kind: String::new(),
      name: String::new(),
    };
    let entry: DefinitionEntry = DefinitionEntry {
      layer: 0,
      location: location.clone(),
      fields: fields
        .iter()
        .zip(self.texts)
        .map(|(field, text)| {
          (
            String::from(field.name),
            DefinitionEntryField {
              value: LtxValue::Text(String::from(*text)),
              location: location.clone(),
            },
          )
        })
        .collect(),
    };
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let mut references: Vec<DefinitionReferenceUse> = Vec::new();
    let part: Option<T> = DefinitionReader::read_definition(&key, &entry, None, &mut issues, &mut references);
    let describe = |path: &str, message: &str| DefinitionArgumentIssue {
      argument: fields.iter().position(|field| field.name == path).unwrap_or_default(),
      message: format!("argument '{path}': {message}"),
    };
    let mut problems: Vec<DefinitionArgumentIssue> = issues
      .iter()
      .map(|issue| describe(issue.field.as_deref().unwrap_or_default(), &issue.message))
      .collect();

    problems.extend(references.iter().filter_map(|reference| {
      names
        .ensure_declared(&reference.target)
        .err()
        .map(|problem| describe(&reference.path, &problem))
    }));

    problems.sort_by_key(|problem| problem.argument);

    part.filter(|_| problems.is_empty()).ok_or(problems)
  }
}
