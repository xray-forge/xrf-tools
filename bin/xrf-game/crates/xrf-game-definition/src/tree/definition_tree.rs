use std::sync::Arc;

use xrf_collections::{BTreeMap, HashMap, HashSet};
use xrf_text::EditDistance;

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::source::definition_file::DefinitionFile;
use crate::source::definition_file_part::DefinitionFilePart;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_key::DefinitionKey;
use crate::tree::definition_patch::DefinitionPatch;
use crate::tree::definition_text::DefinitionText;

/// All definitions of a game with their layers merged, by kind and then by name.
#[derive(Clone, Debug, Default)]
pub(crate) struct DefinitionTree {
  kinds: BTreeMap<String, BTreeMap<String, DefinitionEntry>>,
}

impl DefinitionTree {
  /// Merges `layers` in load order, starting with the base game's.
  ///
  /// `is_complete` says whether every file parsed. When one did not, a patch's missing target may be in it, so it is
  /// not reported.
  pub(crate) fn merge(layers: Vec<Vec<DefinitionFile>>, is_complete: bool, issues: &mut DefinitionIssues) -> Self {
    let mut tree: Self = Self::default();

    for (layer, files) in layers.into_iter().enumerate() {
      let parts: Vec<DefinitionFilePart> = files
        .into_iter()
        .flat_map(|file| Self::drop_repeats(file.parts, issues))
        .collect();
      let bare: Vec<DefinitionFilePart> = parts.iter().filter(|part| part.is_bare()).cloned().collect();
      let (patches, declarations): (Vec<DefinitionFilePart>, Vec<DefinitionFilePart>) =
        parts.into_iter().partition(|part| part.is_patch);

      tree.declare(layer, declarations, issues);
      tree.patch(patches, is_complete, issues);
      tree.check_bare(&bare, issues);
    }

    for (kind, entries) in &tree.kinds {
      for (name, entry) in entries {
        entry.check_lists(
          &DefinitionKey {
            kind: kind.clone(),
            name: name.clone(),
          },
          issues,
        );
      }
    }

    tree
  }

  /// Returns the definitions of `kind` by name.
  pub(crate) fn list_kind(&self, kind: &str) -> impl Iterator<Item = (&str, &DefinitionEntry)> {
    self
      .kinds
      .get(kind)
      .into_iter()
      .flatten()
      .map(|(name, entry)| (name.as_str(), entry))
  }

  /// Returns the kinds that have a definition.
  pub(crate) fn list_kinds(&self) -> impl Iterator<Item = &str> {
    self.kinds.keys().map(String::as_str)
  }

  pub(crate) fn contains(&self, key: &DefinitionKey) -> bool {
    self.get(key).is_some()
  }

  /// Returns the reason `key` is not found, with the closest name of its kind when one is close.
  pub(crate) fn describe_missing(&self, key: &DefinitionKey) -> String {
    match EditDistance::find_closest(&key.name, self.list_kind(&key.kind).map(|(name, _)| name)) {
      Some(name) => format!("nothing declares [{key}]; did you mean '{name}'?"),
      None => format!("nothing declares [{key}]"),
    }
  }

  pub(crate) fn get(&self, key: &DefinitionKey) -> Option<&DefinitionEntry> {
    self.kinds.get(&key.kind)?.get(&key.name)
  }

  /// Removes each header of a file's `parts` that repeats an earlier one, reporting it as a failure.
  fn drop_repeats(parts: Vec<DefinitionFilePart>, issues: &mut DefinitionIssues) -> Vec<DefinitionFilePart> {
    let mut written: HashMap<(DefinitionKey, String, bool), DefinitionLocation> = HashMap::default();
    let mut kept: Vec<DefinitionFilePart> = Vec::with_capacity(parts.len());

    for part in parts {
      let header: (DefinitionKey, String, bool) = (part.key.clone(), part.path.clone(), part.is_patch);

      if let Some(first) = written.get(&header) {
        issues.push(DefinitionIssue::of_definition(
          &part.location,
          &part.key,
          format!("this header is written already at {first}"),
        ));
      } else {
        written.insert(header, part.location.clone());
        kept.push(part);
      }
    }

    kept
  }

  /// Adds the definitions `layer` declares.
  ///
  /// Declaring a name again is a failure, reported once a file: a definition is written in one file, and a later layer
  /// changes it only by a patch.
  fn declare(&mut self, layer: usize, parts: Vec<DefinitionFilePart>, issues: &mut DefinitionIssues) {
    let mut refused: HashSet<(DefinitionKey, Arc<str>)> = HashSet::default();

    for part in parts {
      let entries: &mut BTreeMap<String, DefinitionEntry> = self.kinds.entry(part.key.kind.clone()).or_default();
      let entry: &mut DefinitionEntry = entries.entry(part.key.name.clone()).or_insert_with(|| DefinitionEntry {
        layer,
        location: part.location.clone(),
        fields: BTreeMap::new(),
      });

      if entry.layer != layer || entry.location.file != part.location.file {
        if refused.insert((part.key.clone(), Arc::clone(&part.location.file))) {
          let advice: &str = if entry.layer == layer {
            "one file writes a whole definition"
          } else {
            "mark the header with '!' to change it"
          };

          issues.push(DefinitionIssue::of_definition(
            &part.location,
            &part.key,
            format!("is declared already at {}: {advice}", entry.location),
          ));
        }

        continue;
      }

      for statement in part.statements {
        if let Some(first) = entry.fields.get(&statement.path) {
          issues.push(DefinitionIssue::of_field(
            &statement.location,
            &part.key,
            &statement.path,
            format!("is written already at {}", first.location),
          ));
        } else {
          entry.fields.insert(
            statement.path,
            DefinitionText {
              text: statement.text,
              is_bracketed: statement.is_bracketed,
              location: statement.location,
            },
          );
        }
      }
    }
  }

  /// Warns about each header of `bare`, parts with no line under them, whose part has no field written elsewhere.
  ///
  /// Such a part reads as left out, which its author did not mean. A header in a file whose declaration was refused is
  /// skipped.
  fn check_bare(&self, bare: &[DefinitionFilePart], issues: &mut DefinitionIssues) {
    for part in bare {
      let is_left_out: bool = self
        .get(&part.key)
        .is_some_and(|entry| (part.is_patch || entry.location.file == part.location.file) && !entry.holds(&part.path));

      if is_left_out {
        issues.push(
          DefinitionIssue::of_field(
            &part.location,
            &part.key,
            &part.path,
            "holds nothing, so it reads as left out",
          )
          .into_warning(),
        );
      }
    }
  }

  /// Applies one layer's patches. A patch of an undeclared definition is a failure, reported once a header.
  fn patch(&mut self, parts: Vec<DefinitionFilePart>, is_complete: bool, issues: &mut DefinitionIssues) {
    let mut patches: BTreeMap<DefinitionKey, DefinitionPatch> = BTreeMap::new();

    for part in parts {
      if !self.contains(&part.key) {
        if is_complete {
          issues.push(DefinitionIssue::of_definition(
            &part.location,
            &part.key,
            format!("patches nothing: {}", self.describe_missing(&part.key)),
          ));
        }

        continue;
      }

      let patch: &mut DefinitionPatch = patches.entry(part.key.clone()).or_default();

      for statement in part.statements {
        patch.add(&part.key, statement, issues);
      }
    }

    for (key, patch) in patches {
      if let Some(entry) = self
        .kinds
        .get_mut(&key.kind)
        .and_then(|entries| entries.get_mut(&key.name))
      {
        patch.apply(&key, entry, issues);
      }
    }
  }
}
