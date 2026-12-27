use xrf_collections::BTreeMap;

use crate::read::definition_part::DefinitionPart;
use crate::read::definition_type::DefinitionType;
use crate::schema::definition_kind::DefinitionKind;
use crate::schema::definition_kind_schema::DefinitionKindSchema;
use crate::schema::definition_schema::DefinitionSchema;

/// Kinds of definition a game reads. A loader is given them before any file, as the parts of a kind tell where the name
/// in a header ends.
#[derive(Clone, Debug, Default)]
pub struct DefinitionKinds {
  schemas: BTreeMap<&'static str, &'static DefinitionSchema>,
}

impl DefinitionKinds {
  /// Adds the kind of `T`.
  #[must_use]
  pub fn with<T: DefinitionType>(mut self) -> Self {
    self
      .schemas
      .insert(<T::Kind as DefinitionKind>::NAME, <T as DefinitionPart>::describe());

    self
  }

  /// Returns the kinds, by name.
  pub fn list(&self) -> Vec<DefinitionKindSchema> {
    self
      .schemas
      .iter()
      .map(|(name, schema)| DefinitionKindSchema { name, schema })
      .collect()
  }

  /// Returns whether `kind` names one of them.
  pub fn contains(&self, kind: &str) -> bool {
    self.schemas.contains_key(kind)
  }

  pub(crate) fn get(&self, kind: &str) -> Option<&'static DefinitionSchema> {
    self.schemas.get(kind).copied()
  }

  /// Returns the names of the kinds, in order.
  pub(crate) fn list_names(&self) -> impl Iterator<Item = &'static str> {
    self.schemas.keys().copied()
  }

  /// Splits `text`, a header after its `kind`, into the definition's name and the path inside it.
  ///
  /// The name runs up to the first segment that is a part of the kind, and is one segment for an unknown kind.
  pub(crate) fn split_name<'t>(&self, kind: &str, text: &'t str) -> (&'t str, &'t str) {
    let schema: Option<&DefinitionSchema> = self.get(kind);
    let end: Option<usize> = text
      .match_indices('.')
      .find(|(dot, _)| {
        let next: &str = text[dot + 1..].split('.').next().unwrap_or_default();

        schema.is_none_or(|schema| schema.has_part(next))
      })
      .map(|(dot, _)| dot);

    end.map_or((text, ""), |dot| (&text[..dot], &text[dot + 1..]))
  }
}
