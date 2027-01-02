use std::sync::Arc;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_definition::{
  DefinitionEntry, DefinitionIssue, DefinitionIssues, DefinitionKey, DefinitionLayer, DefinitionNames,
  DefinitionReferenceUse, DefinitionTree,
};
use xrf_game_expression::{ExpressionScope, ExpressionSource};
use xrf_hash::ContentKey;
use xrf_text::EditDistance;

use crate::load::definition_kinds::DefinitionKinds;
use crate::read::definition_reader::DefinitionReader;
use crate::read::definition_reference::DefinitionReference;
use crate::read::definition_template::DefinitionTemplate;
use crate::read::definition_type::DefinitionType;
use crate::schema::definition_kind::DefinitionKind;
use crate::schema::definition_kind_schema::DefinitionKindSchema;

/// Loads a game's definitions: merges the layers, reads the requested kinds, then checks references between
/// definitions.
///
/// Every issue is collected. Use the definitions only when [`Self::finish`] returns no failure.
#[derive(Debug)]
pub struct DefinitionLoader {
  tree: DefinitionTree,
  issues: DefinitionIssues,
  references: Vec<DefinitionReferenceUse>,
  /// Names of definitions that are read apart from these and that these may name.
  others: DefinitionNames,
  kinds: DefinitionKinds,
  /// Kinds whose definitions are refused, so nothing more is said of them.
  refused: BTreeSet<String>,
}

impl DefinitionLoader {
  /// Parses the files of `layers`, definitions of `kinds`, and merges them in order, starting with the base game's.
  pub fn new(kinds: DefinitionKinds, layers: &[DefinitionLayer]) -> Self {
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let mut tree: DefinitionTree = DefinitionTree::read(layers, &kinds.collect_parts(), &mut issues);

    for DefinitionKindSchema {
      name, built_in, wider, ..
    } in kinds.list()
    {
      tree.declare_built_in(name, built_in);

      if let Some(wider) = wider {
        let shared: Vec<String> = tree
          .list_kind(name)
          .map(|(name, _)| String::from(name))
          .filter(|name| !tree.contains(&DefinitionKey::new(wider, name)))
          .collect();

        tree.declare_built_in(wider, shared.iter().map(String::as_str));
      }
    }

    Self {
      tree,
      issues,
      references: Vec::new(),
      others: DefinitionNames::default(),
      kinds,
      refused: BTreeSet::new(),
    }
  }

  /// Lets the definitions name those of `others`, which are read apart from them.
  #[must_use]
  pub fn with_others(mut self, others: DefinitionNames) -> Self {
    self.others = others;
    self
  }

  /// Reads every definition of `T`'s kind, by name. One that does not read is left out and reported as an issue.
  pub fn read<T: DefinitionType>(&mut self) -> BTreeMap<String, T> {
    self.read_with::<T>(|_| None)
  }

  /// Reads every definition of `T`'s kind as [`read`](Self::read) does, with conditions that may name what is in
  /// `scope`.
  pub fn read_in<T: DefinitionType>(&mut self, scope: ExpressionScope<'_>) -> BTreeMap<String, T> {
    self.read_with::<T>(|_| Some(scope))
  }

  /// Reads every definition of `T`'s kind as [`read_in`](Self::read_in) does, each in the scope that `get_scope` gives
  /// for its name.
  pub fn read_each_in<'s, T: DefinitionType>(
    &mut self,
    get_scope: impl Fn(&str) -> ExpressionScope<'s>,
  ) -> BTreeMap<String, T> {
    self.read_with::<T>(|name| Some(get_scope(name)))
  }

  /// Returns the definition `name` of `T`'s kind as it is written, or `None` for an undeclared one.
  pub fn find_template<T: DefinitionType>(&self, name: &str) -> Option<DefinitionTemplate> {
    self
      .tree
      .get(&Self::create_key::<T>(name))
      .cloned()
      .map(DefinitionTemplate::new)
  }

  fn read_with<'s, T: DefinitionType>(
    &mut self,
    get_scope: impl Fn(&str) -> Option<ExpressionScope<'s>>,
  ) -> BTreeMap<String, T> {
    let kind: &'static str = <T::Kind as DefinitionKind>::NAME;
    let mut definitions: BTreeMap<String, T> = BTreeMap::new();

    debug_assert!(self.kinds.contains(kind), "the loader is not given the kind '{kind}'");

    for (name, entry) in self.tree.list_kind(kind) {
      let key: DefinitionKey = DefinitionKey {
        kind: String::from(kind),
        name: String::from(name),
      };

      if ExpressionSource::split(name).is_some() {
        self.issues.push(DefinitionIssue::of_definition(
          entry.get_location(),
          &key,
          "starts with 'fact.', 'event.', 'param.' or 'object.', by which logic reads a value: name it otherwise",
        ));

        continue;
      }

      let definition: Option<T> = DefinitionReader::read_definition(
        &key,
        entry,
        get_scope(name),
        false,
        &mut self.issues,
        &mut self.references,
      );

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

  /// Returns the names of every definition of these, including any that does not read.
  pub fn collect_names(&self) -> DefinitionNames {
    self.tree.collect_names()
  }

  /// Returns a fingerprint of what `T`'s definition `name` says once every layer is merged, so a save can tell that a
  /// definition changed since. Comments and the place of a line in its file change nothing, but for the order of parts
  /// whose order counts. `None` for an undeclared `name`.
  pub fn find_fingerprint<T: DefinitionType>(&self, name: &str) -> Option<u64> {
    let entry: &DefinitionEntry = self.tree.get(&Self::create_key::<T>(name))?;
    let fields = entry
      .list_fields()
      .flat_map(|(path, field)| [String::from(path), field.value.to_string()]);
    let orders = entry
      .list_parts()
      .filter(|path| T::describe().is_ordered(path))
      .flat_map(|path| [String::from(path), entry.list_names(path).join(", ")]);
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
        .push(DefinitionIssue::of_definition(entry.get_location(), &key, message));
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
      self.refused.insert(String::from(kind));

      for (name, entry) in self.tree.list_kind(kind) {
        let key: DefinitionKey = DefinitionKey {
          kind: String::from(kind),
          name: String::from(name),
        };

        self
          .issues
          .push(DefinitionIssue::of_definition(entry.get_location(), &key, message));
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
        .push(DefinitionIssue::of_definition(entry.get_location(), &key, message).into_warning());
    }
  }

  /// Returns whether the definition that `reference` names is declared. One that is not is reported already, so a check
  /// of what a reference names passes it over.
  pub fn is_declared<K: DefinitionKind>(&self, reference: &DefinitionReference<K>) -> bool {
    self.is_key_declared(&DefinitionKey {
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
        .any(|reference| !self.is_key_declared(&reference.target))
  }

  /// Runs the checks that need every kind read, and returns all issues sorted by file and line.
  ///
  /// A reference to an undeclared definition is a failure, and so is a definition with a name that its kind has built
  /// in. An unknown kind is a warning, and so is a name that ends in what is likely a misspelt part of a definition.
  pub fn finish(mut self) -> DefinitionIssues {
    self
      .tree
      .check_references(&self.references, &self.others, &mut self.issues);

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
            entry.get_location(),
            &key,
            format!("nothing reads definitions of kind '{kind}'{advice}"),
          )
          .into_warning(),
        );
      }
    }

    for DefinitionKindSchema { name, schema, .. } in self.kinds.list() {
      if !self.refused.contains(name) {
        self.tree.check_built_in(name, &mut self.issues);
      }

      self
        .tree
        .check_nested_names(name, schema.list_parts(), &mut self.issues);
    }

    self.issues.sort();
    self.issues
  }

  fn is_key_declared(&self, key: &DefinitionKey) -> bool {
    self.tree.is_declared(key) || self.others.ensure_declared(key).is_ok()
  }

  /// Returns the key of `T`'s definition `name`.
  fn create_key<T: DefinitionType>(name: &str) -> DefinitionKey {
    DefinitionKey {
      kind: String::from(<T::Kind as DefinitionKind>::NAME),
      name: String::from(name),
    }
  }
}
