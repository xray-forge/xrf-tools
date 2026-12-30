use xrf_collections::{BTreeMap, BTreeSet};

use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::model::ltx_schema::LtxSchema;
use crate::model::ltx_schema_fields::LtxSchemaFields;
use crate::value::ltx_schema_scalar::LtxSchemaScalar;
use crate::value::ltx_schema_type::LtxSchemaType;

/// Schemas by their names, written without the `$`.
///
/// Check a set that no file filled with [`LtxSchemaRules`](crate::LtxSchemaRules) before its use: the check of a value
/// never ends in one whose schemas describe themselves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LtxSchemaSet {
  pub(crate) schemas: BTreeMap<String, LtxSchema>,
  /// Whether a schema, or the kind that one governs, was lost with a file or a line that does not read.
  pub(crate) is_partial: bool,
}

impl LtxSchemaSet {
  /// Adds `schema` as `name`, in place of any other of that name.
  pub fn insert(&mut self, name: &str, schema: LtxSchema) {
    self.schemas.insert(String::from(name), schema);
  }

  pub fn get(&self, name: &str) -> Option<&LtxSchema> {
    self.schemas.get(name)
  }

  /// Returns every schema by its name, in the order of the names.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &LtxSchema)> {
    self.schemas.iter().map(|(name, schema)| (name.as_str(), schema))
  }

  /// Returns whether nothing was lost in reading the files. When something was, a schema or a kind that seems missing
  /// may be in them.
  pub fn is_complete(&self) -> bool {
    !self.is_partial
  }

  /// Returns each kind of definition that a schema governs, with that schema.
  pub fn list_kinds(&self) -> impl Iterator<Item = (&str, &LtxSchema)> {
    self
      .schemas
      .values()
      .filter_map(|schema| Some((schema.kind.as_deref()?, schema)))
  }

  /// Returns the schema that governs the definitions of `kind`.
  pub fn find_kind(&self, kind: &str) -> Option<&LtxSchema> {
    self
      .list_kinds()
      .find(|(name, _)| *name == kind)
      .map(|(_, schema)| schema)
  }

  /// Returns the kind of definition that the schema `name` governs.
  pub fn get_kind(&self, name: &str) -> Option<&str> {
    self.get(name)?.kind.as_deref()
  }

  /// Returns `value`, or where it names a schema of one value, the type of that value.
  pub fn resolve<'a>(&'a self, value: &'a LtxSchemaType) -> &'a LtxSchemaType {
    let mut resolved: &LtxSchemaType = value;

    // Names that lead back to themselves are a defect the rules report, so the steps are counted.
    for _ in 0..=self.schemas.len() {
      let LtxSchemaType::Schema(name) = resolved else {
        break;
      };
      let Some(named) = self.get(name).and_then(|schema| schema.value.as_ref()) else {
        break;
      };

      resolved = named;
    }

    resolved
  }

  /// Returns the types that one text of a `value` may have: those of a union, however deep, else its own.
  pub fn list_alternatives<'a>(&'a self, value: &'a LtxSchemaType) -> Vec<&'a LtxSchemaType> {
    let mut alternatives: Vec<&LtxSchemaType> = Vec::new();
    // Unions may name each other along many ways, so each name is followed once.
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut open: Vec<&LtxSchemaType> = vec![value];

    while let Some(value) = open.pop() {
      match value {
        LtxSchemaType::AnyOf(types) => open.extend(types.iter().rev()),
        LtxSchemaType::Schema(name) => match self.get(name).and_then(|schema| schema.value.as_ref()) {
          Some(named) if seen.insert(name) => open.push(named),
          Some(_) => {}
          None => alternatives.push(value),
        },
        _ => alternatives.push(value),
      }
    }

    alternatives
  }

  /// Returns `value` and every type inside it, those of the shared values it names among them.
  pub(crate) fn list_nested<'a>(&'a self, value: &'a LtxSchemaType) -> Vec<&'a LtxSchemaType> {
    let mut nested: Vec<&LtxSchemaType> = Vec::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut open: Vec<&LtxSchemaType> = vec![value];

    while let Some(value) = open.pop() {
      nested.push(value);
      open.extend(value.list_inner());

      if let LtxSchemaType::Schema(name) = value
        && let Some(named) = self.get(name).and_then(|schema| schema.value.as_ref())
        && seen.insert(name)
      {
        open.push(named);
      }
    }

    nested
  }

  /// Returns whether a line of `keyword` below a field of `value` may name `word`: a mapping one that the whole value
  /// may be, a description one anywhere inside it.
  pub(crate) fn has_word(&self, value: &LtxSchemaType, keyword: LtxSchemaKeyword, word: &str) -> bool {
    let types: Vec<&LtxSchemaType> = if keyword == LtxSchemaKeyword::Mapping {
      self.list_alternatives(value)
    } else {
      self.list_nested(value)
    };

    types
      .into_iter()
      .any(|value| matches!(value, LtxSchemaType::Enum(words) if words.iter().any(|it| it == word)))
  }

  /// Returns the schema of the fields that `value` holds, `None` when it is one value.
  pub fn find_part(&self, value: &LtxSchemaType) -> Option<&LtxSchema> {
    match self.resolve(value) {
      LtxSchemaType::Schema(name) => self.get(name),
      _ => None,
    }
  }

  /// Returns the fields that a part of `schema` may have, with those that the words written there join by `mapping`.
  ///
  /// `find_word` returns what the part holds at a field: its text, an empty one when it holds something else, or `None`
  /// when nothing is written and the field's default stands.
  pub fn join_fields<'a, 'w>(
    &'a self,
    schema: &'a LtxSchema,
    find_word: impl Fn(&str) -> Option<&'w str>,
  ) -> LtxSchemaFields<'a> {
    LtxSchemaFields::join(self, schema, find_word)
  }

  /// Returns whether a `value` is one text of several numbers, which commas split.
  pub fn is_split(&self, value: &LtxSchemaType) -> bool {
    match self.resolve(value) {
      LtxSchemaType::Scalar { scalar, .. } => scalar.is_split(),
      union @ LtxSchemaType::AnyOf(_) => self
        .list_alternatives(union)
        .into_iter()
        .any(|value| matches!(value, LtxSchemaType::Scalar { scalar, .. } if scalar.is_split())),
      _ => false,
    }
  }

  /// Returns whether a field of `value` may hold fields or names of its own, and so stand under a header of its own.
  pub fn holds_parts(&self, value: &LtxSchemaType) -> bool {
    match self.resolve(value) {
      LtxSchemaType::Schema(_)
      | LtxSchemaType::Map { .. }
      | LtxSchemaType::Scalar {
        scalar: LtxSchemaScalar::Any,
        ..
      } => true,
      LtxSchemaType::List { items, .. } => matches!(self.resolve(items), LtxSchemaType::Schema(_)),
      _ => false,
    }
  }
}
