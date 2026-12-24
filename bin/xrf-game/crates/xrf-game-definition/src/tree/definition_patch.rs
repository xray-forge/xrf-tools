use xrf_collections::BTreeMap;
use xrf_ltx::LtxKeyOperation;

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::source::definition_statement::DefinitionStatement;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_key::DefinitionKey;
use crate::tree::definition_text::DefinitionText;

/// Everything one layer changes in one definition, gathered from all its files before any of it applies, so the order
/// of files and lines never matters.
#[derive(Clone, Debug, Default)]
pub(crate) struct DefinitionPatch {
  statements: BTreeMap<String, Vec<DefinitionStatement>>,
}

impl DefinitionPatch {
  /// The order changes apply in: a field is cleared before it is written anew, and a list loses items before it gains
  /// any.
  const ORDER: [LtxKeyOperation; 4] = [
    LtxKeyOperation::Delete,
    LtxKeyOperation::Set,
    LtxKeyOperation::ListRemove,
    LtxKeyOperation::ListAppend,
  ];

  /// Adds `statement` of a patch of `key`. A field takes one change from a layer, or one removal from its list beside
  /// one addition; a second is a failure naming both lines.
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

  /// Applies every change to `entry`, the definition `key`. Undoing what is not there changes nothing, so it is a
  /// warning.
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
      text,
      location,
    } = statement;
    let held: String = entry.fields.get(path).map(|it| it.text.clone()).unwrap_or_default();
    let mut items: Vec<&str> = DefinitionText::split_items(&held);

    let text: String = match operation {
      LtxKeyOperation::Delete => {
        if !entry.unset(path) {
          issues.push(
            DefinitionIssue::of_field(location, key, path, "is not set, so unsetting it changes nothing")
              .into_warning(),
          );
        }

        return;
      }
      LtxKeyOperation::Set => text.clone(),
      LtxKeyOperation::ListRemove => {
        for removed in DefinitionText::split_items(text) {
          if items.contains(&removed) {
            items.retain(|item| *item != removed);
          } else {
            issues.push(
              DefinitionIssue::of_field(
                location,
                key,
                path,
                format!("does not hold '{removed}', so removing it changes nothing"),
              )
              .into_warning(),
            );
          }
        }

        // A list nothing set stays so, rather than becoming one set to be empty.
        if !entry.fields.contains_key(path) {
          return;
        }

        items.join(", ")
      }
      LtxKeyOperation::ListAppend => {
        items.extend(DefinitionText::split_items(text));
        items.join(", ")
      }
    };

    entry.fields.insert(
      path.clone(),
      DefinitionText {
        text,
        location: location.clone(),
      },
    );
  }
}
