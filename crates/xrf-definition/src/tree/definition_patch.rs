use xrf_collections::{BTreeMap, BTreeSet};
use xrf_ltx::LtxValue;

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::names::definition_key::DefinitionKey;
use crate::source::definition_operation::DefinitionOperation;
use crate::source::definition_statement::DefinitionStatement;
use crate::source::definition_syntax::DefinitionSyntax;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_entry_field::DefinitionEntryField;

/// Changes one layer makes to one definition, gathered from all its files before any applies, so their order never
/// matters.
#[derive(Clone, Debug, Default)]
pub(crate) struct DefinitionPatch {
  statements: Vec<DefinitionStatement>,
  /// Indices in `statements` of those of each path.
  paths: BTreeMap<String, Vec<usize>>,
  /// Line of the last record refused as a whole, whose fields are refused with it.
  refused: Option<DefinitionLocation>,
}

impl DefinitionPatch {
  /// Adds `statement` of a patch of `key`.
  ///
  /// A layer may change a field once, or remove from its list once and add to it once, and may add any number of
  /// records. Any further change is a failure naming both lines.
  pub(crate) fn add(&mut self, key: &DefinitionKey, statement: DefinitionStatement, issues: &mut DefinitionIssues) {
    if self.refused.as_ref() == Some(&statement.location) {
      return;
    }

    let written: &mut Vec<usize> = self.paths.entry(statement.path.clone()).or_default();
    let conflict: Option<&DefinitionStatement> = written
      .iter()
      .filter_map(|index| self.statements.get(*index))
      .find(|it| !it.operation.goes_with(statement.operation));

    if let Some(conflict) = conflict {
      issues.push(DefinitionIssue::of_field(
        &statement.location,
        key,
        &statement.path,
        format!("is changed already at {}", conflict.location),
      ));

      if statement.operation == DefinitionOperation::Replace {
        self.refused = Some(statement.location);
      }
    } else {
      written.push(self.statements.len());
      self.statements.push(statement);
    }
  }

  /// Applies every change of `layer` to `entry`, the definition `key`. Undoing something that is not there is a
  /// warning, and so is writing a record that another layer added, by its number.
  pub(crate) fn apply(
    mut self,
    layer: usize,
    key: &DefinitionKey,
    entry: &mut DefinitionEntry,
    issues: &mut DefinitionIssues,
  ) {
    let mut told: BTreeSet<String> = BTreeSet::new();

    // By line within an operation, as new parts take their places in the order written. The sort is stable, so the
    // fields of one line keep theirs.
    self
      .statements
      .sort_by(|left, right| (left.operation, &left.location).cmp(&(right.operation, &right.location)));

    for statement in &self.statements {
      if statement.operation == DefinitionOperation::Set
        && let Some((record, part)) = entry.find_foreign_record(layer, &statement.path)
        && told.insert(String::from(record))
      {
        let list: &str = record.rsplit_once('.').map_or(record, |(list, _)| list);

        issues.push(
          DefinitionIssue::of_field(
            &statement.location,
            key,
            record,
            format!(
              "is a record that another layer added at {}, and both write it: add one with '>{list} = {{ ... }}'",
              part.location
            ),
          )
          .into_warning(),
        );
      }

      Self::apply_statement(statement, layer, key, entry, issues);
    }
  }

  /// Applies one change of `layer` to `entry`.
  fn apply_statement(
    statement: &DefinitionStatement,
    layer: usize,
    key: &DefinitionKey,
    entry: &mut DefinitionEntry,
    issues: &mut DefinitionIssues,
  ) {
    let DefinitionStatement {
      path,
      operation,
      value,
      location,
    } = statement;
    let refuse = |message: String| DefinitionIssue::of_field(location, key, path, message);

    match operation {
      DefinitionOperation::Unset => {
        if !entry.unset(path, location) {
          issues.push(refuse(String::from("is not set, so unsetting it changes nothing")).into_warning());
        }
      }
      DefinitionOperation::Replace => {
        entry.clear(path, location);
      }
      DefinitionOperation::Set => Self::set(entry, layer, path, value.clone(), location),
      DefinitionOperation::Remove => {
        let held: Vec<LtxValue> = match Self::list_items(entry, path) {
          Ok(held) => held,
          // Reading the unchanged field reports why it does not split.
          Err(_) => return,
        };
        let removed: Vec<LtxValue> = match DefinitionSyntax::split_items(value) {
          Ok(removed) => removed,
          Err(message) => return issues.push(refuse(message)),
        };

        for missing in removed.iter().filter(|item| !held.contains(item)) {
          issues.push(refuse(format!("does not hold '{missing}', so removing it changes nothing")).into_warning());
        }

        // Removing from a list that is not set leaves it unset, rather than set and empty.
        if entry.fields.contains_key(path) {
          let kept: Vec<LtxValue> = held.into_iter().filter(|item| !removed.contains(item)).collect();

          Self::set(entry, layer, path, LtxValue::List(kept), location);
        }
      }
      DefinitionOperation::Append => {
        let Ok(held) = Self::list_items(entry, path) else {
          return;
        };

        match DefinitionSyntax::split_items(value) {
          Ok(added) => Self::set(entry, layer, path, LtxValue::List([held, added].concat()), location),
          Err(message) => issues.push(refuse(message)),
        }
      }
      DefinitionOperation::AppendRecord => {
        let number: u32 = entry.list_numbers(path).last().map_or(1, |last| last.saturating_add(1));

        match statement.list_fields(&format!("{path}.{number}")) {
          Ok(fields) => {
            for field in fields {
              Self::set(entry, layer, &field.path, field.value, location);
            }
          }
          Err(message) => issues.push(refuse(message)),
        }
      }
    }
  }

  /// Returns the items of the list at `path` of `entry`, none when it is not set, or the reason it does not split.
  fn list_items(entry: &DefinitionEntry, path: &str) -> Result<Vec<LtxValue>, String> {
    entry
      .fields
      .get(path)
      .map_or(Ok(Vec::new()), |field| DefinitionSyntax::split_items(&field.value))
  }

  /// Sets the field at `path` of `entry` to `value`, which `layer` writes at `location`.
  fn set(entry: &mut DefinitionEntry, layer: usize, path: &str, value: LtxValue, location: &DefinitionLocation) {
    entry.set(
      layer,
      String::from(path),
      DefinitionEntryField {
        value,
        location: location.clone(),
      },
    );
  }
}
