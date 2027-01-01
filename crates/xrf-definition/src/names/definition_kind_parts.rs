use xrf_collections::{BTreeMap, BTreeSet};
use xrf_ltx_schema::{LtxSchema, LtxSchemaField, LtxSchemaPresence, LtxSchemaSet, LtxSchemaType};

use crate::call::definition_call_holder::DefinitionCallHolder;
use crate::call::definition_call_parameter::DefinitionCallParameter;
use crate::call::definition_call_place::DefinitionCallPlace;
use crate::call::definition_call_signature::DefinitionCallSignature;
use crate::call::definition_call_walk::DefinitionCallWalk;
use crate::call::definition_calls::DefinitionCalls;

/// Parts of each kind of definition, which tell where the name in a header ends and where calls stand for records.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DefinitionKindParts {
  kinds: BTreeMap<String, BTreeSet<String>>,
  calls: BTreeMap<String, Vec<DefinitionCallPlace>>,
}

impl DefinitionKindParts {
  /// Adds `kind` with the names of its `parts`, the fields that may stand under headers of their own.
  #[must_use]
  pub fn with<'p>(mut self, kind: &str, parts: impl IntoIterator<Item = &'p str>) -> Self {
    self
      .kinds
      .insert(String::from(kind), parts.into_iter().map(String::from).collect());

    self
  }

  /// Sets the `places` where definitions of `kind` may hold calls.
  #[must_use]
  pub fn with_calls(mut self, kind: &str, places: Vec<DefinitionCallPlace>) -> Self {
    self.calls.insert(String::from(kind), places);

    self
  }

  /// Returns the places where definitions of `kind` may hold calls.
  pub(crate) fn get_calls(&self, kind: &str) -> &[DefinitionCallPlace] {
    self.calls.get(kind).map_or(&[], Vec::as_slice)
  }

  /// Returns the places inside `schema` where calls stand, by the schemas that name a field for the word of one.
  fn list_places(schemas: &LtxSchemaSet, schema: &LtxSchema) -> Vec<DefinitionCallPlace> {
    let find_part = |value| schemas.find_part(value);

    DefinitionCallWalk::new(
      |schema: &LtxSchema| {
        schema
          .fields
          .iter()
          .filter_map(|(name, field)| {
            let (holder, part): (DefinitionCallHolder, &LtxSchemaType) = match schemas.resolve(&field.value) {
              LtxSchemaType::List { items, .. } => (DefinitionCallHolder::List, items),
              LtxSchemaType::Map { values, .. } => (DefinitionCallHolder::Map, values),
              value => (DefinitionCallHolder::Part, value),
            };

            Some((name.as_str(), holder, find_part(part)?))
          })
          .collect()
      },
      |schema: &LtxSchema| Self::find_calls(schemas, schema),
    )
    .list_places(schema)
  }

  /// Returns the calls that stand for `schema`, if it names the field for their word.
  fn find_calls(schemas: &LtxSchemaSet, schema: &LtxSchema) -> Option<DefinitionCalls> {
    let name: &str = schema.call.as_deref()?;
    let field: &LtxSchemaField = schema.fields.get(name)?;
    let words: Vec<&String> = schemas
      .list_alternatives(&field.value)
      .into_iter()
      .filter_map(|value| match value {
        LtxSchemaType::Enum(words) => Some(words),
        _ => None,
      })
      .flatten()
      .collect();

    // A schema open to any field or word may have lost a line: what a word without fields takes is then unknown.
    let is_open: bool = schema.rest.is_some() || field.value == LtxSchemaType::ANY;
    let calls: DefinitionCalls = DefinitionCalls::new(
      name,
      words
        .into_iter()
        .filter(|word| !is_open || field.mapping.contains_key(*word))
        .map(|word| {
          let parameters = field
            .mapping
            .get(word)
            .and_then(|joined| schemas.get(joined))
            .into_iter()
            .flat_map(|joined| &joined.fields)
            .map(|(name, field)| DefinitionCallParameter {
              name,
              is_optional: field.presence != LtxSchemaPresence::Required,
              is_map: matches!(schemas.resolve(&field.value), LtxSchemaType::Map { .. }),
            });

          (word.as_str(), DefinitionCallSignature::new(parameters))
        }),
    );

    Some(if is_open { calls.into_open() } else { calls })
  }

  /// Splits `text`, a header after its `kind`, into the definition's name and the path inside it.
  ///
  /// The name runs up to the first segment that is a part of the kind, and is one segment for an unknown kind.
  pub(crate) fn split_name<'t>(&self, kind: &str, text: &'t str) -> (&'t str, &'t str) {
    let parts: Option<&BTreeSet<String>> = self.kinds.get(kind);
    let end: Option<usize> = text
      .match_indices('.')
      .find(|(dot, _)| {
        let next: &str = text[dot + 1..].split('.').next().unwrap_or_default();

        parts.is_none_or(|parts| parts.contains(next))
      })
      .map(|(dot, _)| dot);

    end.map_or((text, ""), |dot| (&text[..dot], &text[dot + 1..]))
  }
}

impl From<&LtxSchemaSet> for DefinitionKindParts {
  /// Returns the parts of each kind that a schema governs.
  fn from(schemas: &LtxSchemaSet) -> Self {
    schemas.list_kinds().fold(Self::default(), |parts, (kind, schema)| {
      let places: Vec<DefinitionCallPlace> = Self::list_places(schemas, schema);

      parts.with_calls(kind, places).with(
        kind,
        schema
          .fields
          .iter()
          .filter(|(_, field)| schemas.holds_parts(&field.value))
          .map(|(name, _)| name.as_str()),
      )
    })
  }
}
