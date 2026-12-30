use std::sync::Arc;

use xrf_collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use xrf_job::parallel::prelude::*;
use xrf_text::EditDistance;

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::names::definition_key::DefinitionKey;
use crate::names::definition_kind_parts::DefinitionKindParts;
use crate::names::definition_names::DefinitionNames;
use crate::names::definition_reference_use::DefinitionReferenceUse;
use crate::source::definition_file::DefinitionFile;
use crate::source::definition_file_part::DefinitionFilePart;
use crate::source::definition_header_operation::DefinitionHeaderOperation;
use crate::source::definition_layer::DefinitionLayer;
use crate::source::definition_source::DefinitionSource;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_entry_field::DefinitionEntryField;
use crate::tree::definition_patch::DefinitionPatch;

/// Definitions of every layer merged, by kind and then by name.
#[derive(Clone, Debug)]
pub struct DefinitionTree {
  kinds: BTreeMap<String, BTreeMap<String, DefinitionEntry>>,
  /// Line that deletes each definition no layer declared again since.
  deleted: BTreeMap<DefinitionKey, DefinitionLocation>,
  /// Those that exist without a definition.
  built_in: BTreeSet<DefinitionKey>,
  /// Whether every file parsed. When one did not, what seems missing may be in it.
  is_complete: bool,
}

impl DefinitionTree {
  /// Parses the files of `layers`, definitions of the kinds in `kind_parts`, and merges them in order, starting with
  /// the base game's.
  ///
  /// Every issue is added to `issues`. A file that does not parse is left out whole.
  pub fn read(layers: &[DefinitionLayer], kind_parts: &DefinitionKindParts, issues: &mut DefinitionIssues) -> Self {
    let mut is_complete: bool = true;
    let files: Vec<Vec<DefinitionFile>> = layers
      .iter()
      .map(|layer| {
        let mut sources: Vec<&DefinitionSource> = layer.files.iter().collect();

        // Of two files that declare one name, the later by path is at fault, in whatever order they were listed and
        // whichever separator and case their paths have.
        sources.sort_by_cached_key(|source| source.path.to_lowercase().replace('\\', "/"));

        let parsed: Vec<Result<DefinitionFile, DefinitionIssues>> = sources
          .into_par_iter()
          // A few files hold most of the text, and may stand beside each other.
          .with_max_len(1)
          .map(|source| DefinitionFile::parse(source, kind_parts))
          .collect();

        parsed
          .into_iter()
          .filter_map(|file| {
            file
              .map_err(|failures| {
                is_complete = false;
                issues.append(failures);
              })
              .ok()
          })
          .collect()
      })
      .collect();

    Self::merge(files, is_complete, issues)
  }

  /// Merges `layers` in load order. A patch's missing target is not reported when `is_complete` is false.
  fn merge(layers: Vec<Vec<DefinitionFile>>, is_complete: bool, issues: &mut DefinitionIssues) -> Self {
    let mut tree: Self = Self {
      kinds: BTreeMap::new(),
      deleted: BTreeMap::new(),
      built_in: BTreeSet::new(),
      is_complete,
    };

    for (layer, files) in layers.into_iter().enumerate() {
      let parts: Vec<DefinitionFilePart> = files
        .into_iter()
        .flat_map(|file| Self::drop_repeats(file.parts, issues))
        .collect();
      let bare: Vec<DefinitionFilePart> = parts.iter().filter(|part| part.is_bare()).cloned().collect();
      let (patches, parts): (Vec<DefinitionFilePart>, Vec<DefinitionFilePart>) =
        parts.into_iter().partition(DefinitionFilePart::is_patch);
      let (deletions, declarations): (Vec<DefinitionFilePart>, Vec<DefinitionFilePart>) = parts
        .into_iter()
        .partition(|part| part.operation == DefinitionHeaderOperation::Delete);

      tree.delete(deletions, issues);
      tree.declare(layer, declarations, issues);
      tree.patch(layer, patches, issues);
      tree.check_bare(&bare, issues);
    }

    for (kind, entries) in &tree.kinds {
      for (name, entry) in entries {
        entry.check_lists(&DefinitionKey::new(kind, name), issues);
      }
    }

    tree
  }

  /// Returns whether every file parsed. When one did not, a definition that seems missing may be in it.
  pub fn is_complete(&self) -> bool {
    self.is_complete
  }

  /// Returns the names of every definition, and of those that exist without one.
  pub fn collect_names(&self) -> DefinitionNames {
    let declared = self
      .kinds
      .iter()
      .flat_map(|(kind, entries)| entries.keys().map(move |name| (kind, name)));
    let built_in = self.built_in.iter().map(|key| (&key.kind, &key.name));
    let mut kinds: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

    for (kind, name) in declared.chain(built_in) {
      kinds.entry(kind.clone()).or_default().insert(name.clone());
    }

    DefinitionNames { kinds }
  }

  /// Returns the definitions of `kind` by name.
  pub fn list_kind(&self, kind: &str) -> impl Iterator<Item = (&str, &DefinitionEntry)> {
    self
      .kinds
      .get(kind)
      .into_iter()
      .flatten()
      .map(|(name, entry)| (name.as_str(), entry))
  }

  /// Returns the kinds that have a definition.
  pub fn list_kinds(&self) -> impl Iterator<Item = &str> {
    self.kinds.keys().map(String::as_str)
  }

  pub fn contains(&self, key: &DefinitionKey) -> bool {
    self.get(key).is_some()
  }

  /// Reports each of `references` whose target neither the tree nor `others` has.
  ///
  /// Reports none when a file did not parse, since what seems missing may be in it.
  pub fn check_references(
    &self,
    references: &[DefinitionReferenceUse],
    others: &DefinitionNames,
    issues: &mut DefinitionIssues,
  ) {
    if !self.is_complete {
      return;
    }

    for DefinitionReferenceUse {
      target,
      key,
      path,
      location,
    } in references
    {
      if !self.is_declared(target) && others.ensure_declared(target).is_err() {
        issues.push(DefinitionIssue::of_field(
          location,
          key,
          path,
          self.describe_missing_among(target, others),
        ));
      }
    }
  }

  /// Returns the reason `key` is not found: the line that deletes it, or the closest name of its kind when one is
  /// close.
  pub(crate) fn describe_missing(&self, key: &DefinitionKey) -> String {
    self.describe_missing_among(key, &DefinitionNames::default())
  }

  /// Returns the reason `key` is not found: the line that deletes it, or the closest name of its kind when one is
  /// close, those of `others` among them.
  fn describe_missing_among(&self, key: &DefinitionKey, others: &DefinitionNames) -> String {
    if let Some(location) = self.deleted.get(key) {
      return format!("nothing declares [{key}], as {location} deletes it");
    }

    let names = self.list_kind(&key.kind).map(|(name, _)| name);

    key.describe_missing(
      "nothing",
      names
        .chain(self.list_built_in(&key.kind))
        .chain(others.list_kind(&key.kind)),
    )
  }

  pub fn get(&self, key: &DefinitionKey) -> Option<&DefinitionEntry> {
    self.kinds.get(&key.kind)?.get(&key.name)
  }

  /// Adds `names` of `kind` as those that exist without a definition, so definitions may name them.
  pub fn declare_built_in<'n>(&mut self, kind: &str, names: impl IntoIterator<Item = &'n str>) {
    self
      .built_in
      .extend(names.into_iter().map(|name| DefinitionKey::new(kind, name)));
  }

  /// Reports each definition of `kind` that declares a name which exists without one.
  pub fn check_built_in(&self, kind: &str, issues: &mut DefinitionIssues) {
    for key in self.built_in.iter().filter(|key| key.kind == kind) {
      if let Some(entry) = self.get(key) {
        issues.push(DefinitionIssue::of_definition(
          entry.get_location(),
          key,
          "is one the game declares itself: name it otherwise",
        ));
      }
    }
  }

  /// Splits the `name` of a definition of `kind` that is below another definition, `wpn_ak74.fier` below `wpn_ak74`,
  /// into that one's name and the rest.
  pub(crate) fn split_nested<'n>(&self, kind: &str, name: &'n str) -> Option<(&'n str, &'n str)> {
    let entries: &BTreeMap<String, DefinitionEntry> = self.kinds.get(kind)?;

    name
      .rsplit_once('.')
      .filter(|(parent, _)| entries.contains_key(*parent))
  }

  /// Warns about each definition of `kind` named as one of its `fields` is below another definition, or nearly:
  /// `weapon.wpn_ak74.fier`.
  pub fn check_nested_names<'n>(
    &self,
    kind: &str,
    fields: impl Iterator<Item = &'n str> + Clone,
    issues: &mut DefinitionIssues,
  ) {
    for (name, entry) in self.list_kind(kind) {
      let Some((parent, last)) = self.split_nested(kind, name) else {
        continue;
      };
      let Some(closest) = EditDistance::find_closest(last, fields.clone()) else {
        continue;
      };
      let key: DefinitionKey = DefinitionKey::new(kind, name);

      issues.push(
        DefinitionIssue::of_definition(
          entry.get_location(),
          &key,
          format!("is a definition of its own beside [{kind}.{parent}]; did you mean its field '{closest}'?"),
        )
        .into_warning(),
      );
    }
  }

  /// Returns whether `key` has a definition or exists without one.
  pub fn is_declared(&self, key: &DefinitionKey) -> bool {
    self.contains(key) || self.built_in.contains(key)
  }

  /// Returns the names of `kind` that exist without a definition.
  pub(crate) fn list_built_in(&self, kind: &str) -> impl Iterator<Item = &str> {
    self
      .built_in
      .iter()
      .filter(move |key| key.kind == kind)
      .map(|key| key.name.as_str())
  }

  /// Removes each header of a file's `parts` that repeats an earlier one, reporting it as a failure.
  fn drop_repeats(parts: Vec<DefinitionFilePart>, issues: &mut DefinitionIssues) -> Vec<DefinitionFilePart> {
    let mut written: HashMap<(DefinitionKey, String, DefinitionHeaderOperation), DefinitionLocation> =
      HashMap::default();
    let mut kept: Vec<DefinitionFilePart> = Vec::with_capacity(parts.len());

    for part in parts {
      let header: (DefinitionKey, String, DefinitionHeaderOperation) =
        (part.key.clone(), part.path.clone(), part.operation);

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

  /// Deletes the definitions that `parts`, one layer's, name. Deleting one that no earlier layer declares is a warning.
  fn delete(&mut self, parts: Vec<DefinitionFilePart>, issues: &mut DefinitionIssues) {
    for DefinitionFilePart { key, location, .. } in parts {
      let is_deleted: bool = self
        .kinds
        .get_mut(&key.kind)
        .is_some_and(|entries| entries.remove(&key.name).is_some());

      if is_deleted {
        self.deleted.insert(key, location);
      } else if self.is_complete {
        let reason: String = if self.deleted.contains_key(&key) {
          self.describe_missing(&key)
        } else {
          // This layer may still declare it.
          key.describe_missing("no earlier layer", self.list_kind(&key.kind).map(|(name, _)| name))
        };
        let message: String = format!("deletes nothing: {reason}");

        issues.push(DefinitionIssue::of_definition(&location, &key, message).into_warning());
      }
    }
  }

  /// Adds the definitions `layer` declares.
  ///
  /// Declaring a name again is a failure, reported once a file: a definition is written in one file, and a later layer
  /// changes it only by a patch.
  fn declare(&mut self, layer: usize, parts: Vec<DefinitionFilePart>, issues: &mut DefinitionIssues) {
    let mut refused: HashSet<(DefinitionKey, Arc<str>)> = HashSet::default();

    for part in parts {
      self.deleted.remove(&part.key);

      let entries: &mut BTreeMap<String, DefinitionEntry> = self.kinds.entry(part.key.kind.clone()).or_default();
      let entry: &mut DefinitionEntry = entries
        .entry(part.key.name.clone())
        .or_insert_with(|| DefinitionEntry::new(layer, part.location.clone()));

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
  }

  /// Warns about each header of `bare`, parts with no line under them, whose part has no field written elsewhere.
  ///
  /// Such a part reads as left out, which its author did not mean. A header in a file whose declaration was refused is
  /// skipped.
  fn check_bare(&self, bare: &[DefinitionFilePart], issues: &mut DefinitionIssues) {
    for part in bare {
      let is_left_out: bool = self.get(&part.key).is_some_and(|entry| {
        (part.is_patch() || entry.location.file == part.location.file) && !entry.holds(&part.path)
      });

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

  /// Applies the patches of `layer`. A patch of an undeclared definition is a failure, reported once a header, and one
  /// of a deleted definition a warning, since nothing is left to change.
  fn patch(&mut self, layer: usize, parts: Vec<DefinitionFilePart>, issues: &mut DefinitionIssues) {
    let mut patches: BTreeMap<DefinitionKey, DefinitionPatch> = BTreeMap::new();

    for part in parts {
      if !self.contains(&part.key) {
        if self.is_complete {
          let issue: DefinitionIssue = DefinitionIssue::of_definition(
            &part.location,
            &part.key,
            format!(
              "patches nothing in the files read with it: {}",
              self.describe_missing(&part.key)
            ),
          );

          issues.push(if self.deleted.contains_key(&part.key) {
            issue.into_warning()
          } else {
            issue
          });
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
        patch.apply(layer, &key, entry, issues);
      }
    }
  }
}
