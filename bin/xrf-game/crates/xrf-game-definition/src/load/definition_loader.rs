use std::sync::Arc;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_expression::ExpressionScope;
use xrf_hash::ContentKey;
use xrf_text::EditDistance;

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::load::definition_kinds::DefinitionKinds;
use crate::load::definition_names::DefinitionNames;
use crate::read::definition_reader::DefinitionReader;
use crate::read::definition_reference::DefinitionReference;
use crate::read::definition_reference_use::DefinitionReferenceUse;
use crate::read::definition_type::DefinitionType;
use crate::schema::definition_kind::DefinitionKind;
use crate::schema::definition_kind_schema::DefinitionKindSchema;
use crate::source::definition_file::DefinitionFile;
use crate::source::definition_layer::DefinitionLayer;
use crate::tree::definition_entry::DefinitionEntry;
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
  kinds: DefinitionKinds,
  /// Whether every file parsed. When one did not, a missing definition may be in it, so it is not reported.
  is_complete: bool,
}

impl DefinitionLoader {
  /// Parses the files of `layers`, definitions of `kinds`, and merges them in order, starting with the base game's.
  pub fn new(kinds: DefinitionKinds, layers: &[DefinitionLayer]) -> Self {
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let files: Vec<Vec<DefinitionFile>> = layers
      .iter()
      .map(|layer| {
        layer
          .files
          .iter()
          .filter_map(|source| DefinitionFile::parse(source, &kinds, &mut issues))
          .collect()
      })
      .collect();
    let is_complete: bool = issues.count_failures() == 0;

    Self {
      tree: DefinitionTree::merge(files, is_complete, &mut issues),
      issues,
      references: Vec::new(),
      kinds,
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

    debug_assert!(self.kinds.contains(kind), "the loader is not given the kind '{kind}'");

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

  /// Declares `name`, of `T`'s kind, as one the game has without a definition, so that definitions may name it. It is a
  /// failure for one to declare it too. Call it before the kind is read.
  pub fn declare_native<T: DefinitionType>(&mut self, name: &str) {
    self.push_definition_failure::<T>(name, "is one the game declares itself: name it otherwise");
    self.tree.declare_native(Self::create_key::<T>(name));
  }

  /// Returns the kinds it reads.
  pub fn get_kinds(&self) -> &DefinitionKinds {
    &self.kinds
  }

  /// Lists the names of the definitions of `T`'s kind, including any that does not read.
  pub fn list_names<T: DefinitionType>(&self) -> impl Iterator<Item = &str> {
    self
      .tree
      .list_kind(<T::Kind as DefinitionKind>::NAME)
      .map(|(name, _)| name)
  }

  /// Returns the names of every definition, including any that does not read.
  pub fn collect_names(&self) -> DefinitionNames {
    DefinitionNames {
      kinds: self
        .tree
        .list_kinds()
        .map(|kind| {
          let declared = self.tree.list_kind(kind).map(|(name, _)| name);
          let names: BTreeSet<String> = declared.chain(self.tree.list_native(kind)).map(String::from).collect();

          (String::from(kind), names)
        })
        .collect(),
    }
  }

  /// Returns a fingerprint of what `T`'s definition `name` says once every layer is merged, so a save can tell that a
  /// definition changed since. Comments and the place of a line in its file change nothing, but for the order of parts
  /// whose order counts. `None` for an undeclared `name`.
  pub fn find_fingerprint<T: DefinitionType>(&self, name: &str) -> Option<u64> {
    let entry: &DefinitionEntry = self.tree.get(&Self::create_key::<T>(name))?;
    let fields = entry
      .fields
      .iter()
      .flat_map(|(path, field)| [path.clone(), field.value.to_string()]);
    let orders = entry
      .parts
      .keys()
      .filter(|path| T::describe().is_ordered(path))
      .flat_map(|path| [path.clone(), entry.list_names(path).join(", ")]);
    let written: Vec<String> = fields.chain(orders).collect();
    let parts: Vec<&[u8]> = written.iter().map(String::as_bytes).collect();
    let key: [u8; 16] = ContentKey::of_parts(&parts);
    // Half of the key tells the few versions of one definition apart.
    let (half, _) = key.split_first_chunk::<8>()?;

    Some(u64::from_le_bytes(*half))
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

  /// Reports every definition of a kind that `is_read` does not take as a failure with `message`, for files that hold
  /// only some of the loader's kinds.
  pub fn refuse_other_kinds(&mut self, is_read: impl Fn(&str) -> bool, message: &str) {
    for kind in self
      .tree
      .list_kinds()
      .filter(|kind| self.kinds.contains(kind) && !is_read(kind))
    {
      for (name, entry) in self.tree.list_kind(kind) {
        let key: DefinitionKey = DefinitionKey {
          kind: String::from(kind),
          name: String::from(name),
        };

        self
          .issues
          .push(DefinitionIssue::of_definition(&entry.location, &key, message));
      }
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

  /// Returns whether the definition that `reference` names is declared. One that is not is reported already, so a check
  /// of what a reference names passes it over.
  pub fn is_declared<K: DefinitionKind>(&self, reference: &DefinitionReference<K>) -> bool {
    self.tree.is_declared(&DefinitionKey {
      kind: String::from(K::NAME),
      name: String::from(reference.get_name()),
    })
  }

  /// Returns whether a failure was found so far, a reference to nothing among them. A check of what is unused is then
  /// skipped, since the user may be among the definitions refused.
  pub fn has_failures(&self) -> bool {
    self.issues.count_failures() > 0
      || self
        .references
        .iter()
        .any(|reference| !self.tree.is_declared(&reference.target))
  }

  /// Runs the checks that need every kind read, and returns all issues sorted by file and line.
  ///
  /// A reference to an undeclared definition is a failure. An unknown kind is a warning, and so is a name that ends in
  /// what is likely a misspelt part of a definition.
  pub fn finish(self) -> DefinitionIssues {
    self.finish_among(&DefinitionNames::default())
  }

  /// Finishes as [`Self::finish`] does for files that may name definitions of others, whose names are `others`.
  pub fn finish_among(mut self, others: &DefinitionNames) -> DefinitionIssues {
    if self.is_complete {
      for DefinitionReferenceUse {
        target,
        key,
        path,
        location,
      } in &self.references
      {
        if !self.tree.is_declared(target) && others.ensure_declared(target).is_err() {
          self.issues.push(DefinitionIssue::of_field(
            location,
            key,
            path,
            self.tree.describe_missing_among(target, others),
          ));
        }
      }
    }

    for kind in self.tree.list_kinds().filter(|kind| !self.kinds.contains(kind)) {
      let advice: String = EditDistance::find_closest(kind, self.kinds.list_names())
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

    self.check_nested_names();
    self.issues.sort();
    self.issues
  }

  /// Warns about each definition named as a field of another would be, or nearly: `weapon.wpn_ak74.fier`.
  fn check_nested_names(&mut self) {
    for DefinitionKindSchema { name: kind, schema } in self.kinds.list() {
      for (name, entry) in self.tree.list_kind(kind) {
        let Some((parent, last)) = name.rsplit_once('.') else {
          continue;
        };

        if !self.tree.contains(&DefinitionKey {
          kind: String::from(kind),
          name: String::from(parent),
        }) {
          continue;
        }

        let fields = schema.fields.iter().map(|field| field.name);
        let Some(closest) = EditDistance::find_closest(last, fields) else {
          continue;
        };
        let key: DefinitionKey = DefinitionKey {
          kind: String::from(kind),
          name: String::from(name),
        };

        self.issues.push(
          DefinitionIssue::of_definition(
            &entry.location,
            &key,
            format!("is a definition of its own beside [{kind}.{parent}]; did you mean its field '{closest}'?"),
          )
          .into_warning(),
        );
      }
    }
  }

  /// Returns the key of `T`'s definition `name`.
  fn create_key<T: DefinitionType>(name: &str) -> DefinitionKey {
    DefinitionKey {
      kind: String::from(<T::Kind as DefinitionKind>::NAME),
      name: String::from(name),
    }
  }
}
