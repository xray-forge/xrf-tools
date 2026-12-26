use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_text::EditDistance;

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::read::definition_part::DefinitionPart;
use crate::read::definition_reader::DefinitionReader;
use crate::read::definition_reference_use::DefinitionReferenceUse;
use crate::read::definition_type::DefinitionType;
use crate::schema::definition_kind::DefinitionKind;
use crate::schema::definition_kind_schema::DefinitionKindSchema;
use crate::schema::definition_schema::DefinitionSchema;
use crate::source::definition_file::DefinitionFile;
use crate::source::definition_layer::DefinitionLayer;
use crate::tree::definition_key::DefinitionKey;
use crate::tree::definition_tree::DefinitionTree;

/// Loads a game's definitions: merges its layers, reads each kind it is asked for, then checks what definitions say of
/// each other. A check of the files and a game's start load the same way, so what one passes the other takes.
///
/// Every issue is collected. The definitions are the game's to use only where [`Self::finish`] returns no failure.
#[derive(Debug)]
pub struct DefinitionLoader {
  tree: DefinitionTree,
  issues: DefinitionIssues,
  references: Vec<DefinitionReferenceUse>,
  /// What each kind read so far holds.
  kinds: BTreeMap<&'static str, &'static DefinitionSchema>,
  /// Whether every file read. Where one did not, what seems missing may be in it.
  is_complete: bool,
}

impl DefinitionLoader {
  /// Reads the files of `layers` and merges them in order, the first the base game's.
  pub fn new(layers: &[DefinitionLayer]) -> Self {
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let files: Vec<Vec<DefinitionFile>> = layers
      .iter()
      .map(|layer| {
        layer
          .files
          .iter()
          .filter_map(|source| DefinitionFile::parse(source, &mut issues))
          .collect()
      })
      .collect();
    let is_complete: bool = issues.count_failures() == 0;

    Self {
      tree: DefinitionTree::merge(files, is_complete, &mut issues),
      issues,
      references: Vec::new(),
      kinds: BTreeMap::new(),
      is_complete,
    }
  }

  /// Reads every definition of `T`'s kind, by name; one that does not read is left out, told as an issue.
  pub fn read<T: DefinitionType>(&mut self) -> BTreeMap<String, T> {
    let kind: &'static str = <T::Kind as DefinitionKind>::NAME;
    let mut definitions: BTreeMap<String, T> = BTreeMap::new();

    self.kinds.insert(kind, <T as DefinitionPart>::describe());

    for (name, entry) in self.tree.list_kind(kind) {
      let key: DefinitionKey = DefinitionKey {
        kind: String::from(kind),
        name: String::from(name),
      };

      if let Some(definition) = DefinitionReader::read_definition(&key, entry, &mut self.issues, &mut self.references) {
        definitions.insert(key.name, definition);
      }
    }

    definitions
  }

  /// Reads every definition of `T`'s kind as [`read`](Self::read) does, for many others to share.
  pub fn read_shared<T: DefinitionType>(&mut self) -> BTreeMap<String, Arc<T>> {
    self
      .read()
      .into_iter()
      .map(|(name, definition)| (name, Arc::new(definition)))
      .collect()
  }

  /// Returns every kind read so far, by name.
  pub fn list_kinds(&self) -> Vec<DefinitionKindSchema> {
    self
      .kinds
      .iter()
      .map(|(name, schema)| DefinitionKindSchema { name, schema })
      .collect()
  }

  /// Fails definition `name` of `T`'s kind for what only the system reading it knows is wrong, such as two fields that
  /// do not go together, at the line that writes the field at `path`, else at the definition's own.
  pub fn push_failure<T: DefinitionType>(&mut self, name: &str, path: &str, message: impl Into<String>) {
    let key: DefinitionKey = Self::create_key::<T>(name);

    if let Some(entry) = self.tree.get(&key) {
      self
        .issues
        .push(DefinitionIssue::of_field(entry.locate(path), &key, path, message));
    }
  }

  /// Warns of definition `name` of `T`'s kind as a whole, for what only the system reading it knows is odd, such as
  /// one nothing in the game is made by.
  pub fn push_warning<T: DefinitionType>(&mut self, name: &str, message: impl Into<String>) {
    let key: DefinitionKey = Self::create_key::<T>(name);

    if let Some(entry) = self.tree.get(&key) {
      self
        .issues
        .push(DefinitionIssue::of_definition(&entry.location, &key, message).into_warning());
    }
  }

  /// Checks what only the whole game shows, once every kind is read, and returns every issue in the order of the files:
  /// a name nothing declares is a failure, a kind nothing read a warning.
  pub fn finish(mut self) -> DefinitionIssues {
    if self.is_complete {
      for DefinitionReferenceUse {
        target,
        key,
        path,
        location,
      } in &self.references
      {
        if !self.tree.contains(target) {
          self.issues.push(DefinitionIssue::of_field(
            location,
            key,
            path,
            self.tree.describe_missing(target),
          ));
        }
      }
    }

    for kind in self.tree.list_kinds().filter(|kind| !self.kinds.contains_key(kind)) {
      let advice: String = EditDistance::find_closest(kind, self.kinds.keys().copied())
        .map(|closest| format!("; did you mean '{closest}'?"))
        .unwrap_or_default();

      for (name, entry) in self.tree.list_kind(kind) {
        let key: DefinitionKey = DefinitionKey {
          kind: String::from(kind),
          name: String::from(name),
        };

        self.issues.push(
          DefinitionIssue::of_definition(
            &entry.location,
            &key,
            format!("nothing reads definitions of kind '{kind}'{advice}"),
          )
          .into_warning(),
        );
      }
    }

    self.issues.sort();
    self.issues
  }

  /// The key of `T`'s definition `name`.
  fn create_key<T: DefinitionType>(name: &str) -> DefinitionKey {
    DefinitionKey {
      kind: String::from(<T::Kind as DefinitionKind>::NAME),
      name: String::from(name),
    }
  }
}
