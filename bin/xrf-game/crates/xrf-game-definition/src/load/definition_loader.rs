use std::sync::Arc;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_expression::ExpressionScope;
use xrf_text::EditDistance;

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::load::definition_names::DefinitionNames;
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

/// Loads a game's definitions: merges the layers, reads the requested kinds, then checks references between
/// definitions.
///
/// Every issue is collected. Use the definitions only when [`Self::finish`] returns no failure.
#[derive(Debug)]
pub struct DefinitionLoader {
  tree: DefinitionTree,
  issues: DefinitionIssues,
  references: Vec<DefinitionReferenceUse>,
  /// Schema of each kind read so far, by the kind's name.
  kinds: BTreeMap<&'static str, &'static DefinitionSchema>,
  /// Whether every file parsed. When one did not, a missing definition may be in it, so it is not reported.
  is_complete: bool,
}

impl DefinitionLoader {
  /// Parses the files of `layers` and merges them in order, starting with the base game's.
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

  /// Reads every definition of `T`'s kind, by name. One that does not read is left out and reported as an issue.
  pub fn read<T: DefinitionType>(&mut self) -> BTreeMap<String, T> {
    self.read_with::<T>(None)
  }

  /// Reads every definition of `T`'s kind as [`read`](Self::read) does, with conditions that may name what is in
  /// `scope`.
  pub fn read_in<T: DefinitionType>(&mut self, scope: ExpressionScope<'_>) -> BTreeMap<String, T> {
    self.read_with::<T>(Some(scope))
  }

  fn read_with<T: DefinitionType>(&mut self, scope: Option<ExpressionScope<'_>>) -> BTreeMap<String, T> {
    let kind: &'static str = <T::Kind as DefinitionKind>::NAME;
    let mut definitions: BTreeMap<String, T> = BTreeMap::new();

    self.kinds.insert(kind, <T as DefinitionPart>::describe());

    for (name, entry) in self.tree.list_kind(kind) {
      let key: DefinitionKey = DefinitionKey {
        kind: String::from(kind),
        name: String::from(name),
      };

      let definition: Option<T> =
        DefinitionReader::read_definition(&key, entry, scope, &mut self.issues, &mut self.references);

      if let Some(definition) = definition {
        definitions.insert(key.name, definition);
      }
    }

    definitions
  }

  /// Reads every definition of `T`'s kind as [`read`](Self::read) does, each in an [`Arc`].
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

  /// Returns the names of every definition, including any that does not read.
  pub fn collect_names(&self) -> DefinitionNames {
    DefinitionNames {
      kinds: self
        .tree
        .list_kinds()
        .map(|kind| {
          let names: BTreeSet<String> = self.tree.list_kind(kind).map(|(name, _)| String::from(name)).collect();

          (String::from(kind), names)
        })
        .collect(),
    }
  }

  /// Adds a reference to `target` that the field at `path` of definition `name` writes as plain text, checked as a
  /// [`DefinitionReference`](crate::DefinitionReference) is. An undeclared `name` is ignored.
  pub fn push_reference<T: DefinitionType>(&mut self, name: &str, path: &str, target: DefinitionKey) {
    let key: DefinitionKey = Self::create_key::<T>(name);

    if let Some(entry) = self.tree.get(&key) {
      self.references.push(DefinitionReferenceUse {
        location: entry.locate(path).clone(),
        target,
        key,
        path: String::from(path),
      });
    }
  }

  /// Reports a failure of definition `name` that only the system reading it can find, such as two conflicting fields.
  ///
  /// The issue is at the line of the field at `path`, or at the definition's header when that field is not written. An
  /// undeclared `name` is ignored.
  pub fn push_failure<T: DefinitionType>(&mut self, name: &str, path: &str, message: impl Into<String>) {
    let key: DefinitionKey = Self::create_key::<T>(name);

    if let Some(entry) = self.tree.get(&key) {
      self
        .issues
        .push(DefinitionIssue::of_field(entry.locate(path), &key, path, message));
    }
  }

  /// Reports a failure of definition `name` as a whole that only the system reading it can find, such as a name it does
  /// not take.
  ///
  /// An undeclared `name` is ignored.
  pub fn push_definition_failure<T: DefinitionType>(&mut self, name: &str, message: impl Into<String>) {
    let key: DefinitionKey = Self::create_key::<T>(name);

    if let Some(entry) = self.tree.get(&key) {
      self
        .issues
        .push(DefinitionIssue::of_definition(&entry.location, &key, message));
    }
  }

  /// Reports a warning of definition `name` as a whole that only the system reading it can find, such as an unused
  /// definition.
  ///
  /// An undeclared `name` is ignored.
  pub fn push_warning<T: DefinitionType>(&mut self, name: &str, message: impl Into<String>) {
    let key: DefinitionKey = Self::create_key::<T>(name);

    if let Some(entry) = self.tree.get(&key) {
      self
        .issues
        .push(DefinitionIssue::of_definition(&entry.location, &key, message).into_warning());
    }
  }

  /// Runs the checks that need every kind read, and returns all issues sorted by file and line.
  ///
  /// A reference to an undeclared definition is a failure. A kind nothing read is a warning.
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

  /// Returns the key of `T`'s definition `name`.
  fn create_key<T: DefinitionType>(name: &str) -> DefinitionKey {
    DefinitionKey {
      kind: String::from(<T::Kind as DefinitionKind>::NAME),
      name: String::from(name),
    }
  }
}
