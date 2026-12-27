use xrf_collections::BTreeMap;
use xrf_ltx::{LtxKeyOperation, LtxValue};

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::source::definition_statement::DefinitionStatement;
use crate::source::definition_syntax::DefinitionSyntax;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_entry_field::DefinitionEntryField;
use crate::tree::definition_key::DefinitionKey;

/// Changes one layer makes to one definition, gathered from all its files before any applies, so their order never
/// matters.
#[derive(Clone, Debug, Default)]
pub(crate) struct DefinitionPatch {
  statements: BTreeMap<String, Vec<DefinitionStatement>>,
}

impl DefinitionPatch {
  /// Order the changes apply in: a field is cleared before it is set, and a list loses items before it gains any.
  const ORDER: [LtxKeyOperation; 4] = [
    LtxKeyOperation::Delete,
    LtxKeyOperation::Set,
    LtxKeyOperation::ListRemove,
    LtxKeyOperation::ListAppend,
  ];

  /// Adds `statement` of a patch of `key`.
  ///
  /// A layer may change a field once, or remove from its list once and add to it once. Any further change is a failure
  /// naming both lines.
  pub(crate) fn add(&mut self, key: &DefinitionKey, statement: DefinitionStatement, issues: &mut DefinitionIssues) {
    let is_list =
      |operation: LtxKeyOperation| matches!(operation, LtxKeyOperation::ListAppend | LtxKeyOperation::ListRemove);
    let written: &mut Vec<DefinitionStatement> = self.statements.entry(statement.path.clone()).or_default();
    let conflict: Option<&DefinitionStatement> = written
      .iter()
      .find(|it| it.operation == statement.operation || !is_list(it.operation) || !is_list(statement.operation));

    if let Some(conflict) = conflict {
      issues.push(DefinitionIssue::of_field(
        &statement.location,
        key,
        &statement.path,
        format!("is changed already at {}", conflict.location),
      ));
    } else {
      written.push(statement);
    }
  }

  /// Applies every change to `entry`, the definition `key`. Undoing something that is not there is a warning.
  pub(crate) fn apply(self, key: &DefinitionKey, entry: &mut DefinitionEntry, issues: &mut DefinitionIssues) {
    for operation in Self::ORDER {
      for statement in self
        .statements
        .values()
        .flatten()
        .filter(|it| it.operation == operation)
      {
        Self::apply_statement(statement, key, entry, issues);
      }
    }
  }

  /// Applies one change to `entry`.
  fn apply_statement(
    statement: &DefinitionStatement,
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

    let value: LtxValue = match operation {
      LtxKeyOperation::Delete => {
        if !entry.unset(path) {
          issues.push(
            DefinitionIssue::of_field(location, key, path, "is not set, so unsetting it changes nothing")
              .into_warning(),
          );
        }

        return;
      }
      LtxKeyOperation::Set => value.clone(),
      LtxKeyOperation::ListRemove | LtxKeyOperation::ListAppend => {
        let held: Option<&DefinitionEntryField> = entry.fields.get(path);
        let items: Vec<LtxValue> = match held.map(|field| DefinitionSyntax::split_items(&field.value)) {
          Some(Ok(items)) => items,
          // Reading the unchanged field reports why it does not split.
          Some(Err(_)) => return,
          None => Vec::new(),
        };
        let changed: Vec<LtxValue> = match DefinitionSyntax::split_items(value) {
          Ok(changed) => changed,
          Err(message) => {
            issues.push(DefinitionIssue::of_field(location, key, path, message));

            return;
          }
        };

        if *operation == LtxKeyOperation::ListAppend {
          LtxValue::List([items, changed].concat())
        } else {
          for missing in changed.iter().filter(|item| !items.contains(item)) {
            issues.push(
              DefinitionIssue::of_field(
                location,
                key,
                path,
                format!("does not hold '{missing}', so removing it changes nothing"),
              )
              .into_warning(),
            );
          }

          // Removing from a list that is not set leaves it unset, rather than set and empty.
          if held.is_none() {
            return;
          }

          LtxValue::List(items.into_iter().filter(|item| !changed.contains(item)).collect())
        }
      }
    };

    entry.fields.insert(
      path.clone(),
      DefinitionEntryField {
        value,
        location: location.clone(),
      },
    );
  }
}
