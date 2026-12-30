use std::sync::Arc;

use xrf_collections::BTreeSet;

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::names::definition_key::DefinitionKey;
use crate::source::definition_file_part::DefinitionFilePart;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_entry_field::DefinitionEntryField;
use crate::tree::definition_tree::DefinitionTree;

/// Definition that one layer declares, read from its headers in every file of the layer.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionDeclaration {
  pub(crate) key: DefinitionKey,
  /// `None` when an earlier layer declares the definition, so this one may only patch it.
  pub(crate) entry: Option<DefinitionEntry>,
  pub(crate) issues: DefinitionIssues,
}

impl DefinitionDeclaration {
  /// Moves the lines of `parts`, all that `layer` writes of one definition and at least one, into its entry. `tree`
  /// holds the earlier layers.
  ///
  /// Declaring a name again is a failure, reported once a file: a definition is written in one file, and a later layer
  /// changes it only by a patch.
  pub(crate) fn read(tree: &DefinitionTree, layer: usize, parts: &mut [DefinitionFilePart]) -> Self {
    let key: DefinitionKey = parts[0].key.clone();
    let earlier: Option<&DefinitionEntry> = tree.get(&key);
    let mut entry: Option<DefinitionEntry> = None;
    let mut refused: BTreeSet<Arc<str>> = BTreeSet::new();
    let mut issues: DefinitionIssues = DefinitionIssues::default();

    for part in parts {
      let conflict: Option<(&DefinitionLocation, &str)> = match (earlier, &entry) {
        (Some(earlier), _) => Some((&earlier.location, "mark the header with '!' to change it")),
        (None, Some(entry)) if entry.location.file != part.location.file => {
          Some((&entry.location, "one file writes a whole definition"))
        }
        (None, _) => None,
      };

      if let Some((first, advice)) = conflict {
        if refused.insert(Arc::clone(&part.location.file)) {
          issues.push(DefinitionIssue::of_definition(
            &part.location,
            &key,
            format!("is declared already at {first}: {advice}"),
          ));
        }

        continue;
      }

      let entry: &mut DefinitionEntry = entry.get_or_insert_with(|| DefinitionEntry::new(layer, part.location.clone()));

      for statement in std::mem::take(&mut part.statements) {
        if let Some(first) = entry.fields.get(&statement.path) {
          issues.push(DefinitionIssue::of_field(
            &statement.location,
            &key,
            &statement.path,
            format!("is written already at {}", first.location),
          ));
        } else {
          entry.set(
            layer,
            statement.path,
            DefinitionEntryField {
              value: statement.value,
              location: statement.location,
            },
          );
        }
      }
    }

    Self { key, entry, issues }
  }
}
