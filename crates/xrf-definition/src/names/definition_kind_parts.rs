use xrf_collections::{BTreeMap, BTreeSet};
use xrf_ltx_schema::LtxSchemaSet;

/// Parts of each kind of definition, which tell where the name in a header ends.
#[derive(Clone, Debug, Default)]
pub struct DefinitionKindParts {
  kinds: BTreeMap<String, BTreeSet<String>>,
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
    schemas
      .iter()
      .filter_map(|(_, schema)| Some((schema.kind.as_deref()?, schema)))
      .fold(Self::default(), |parts, (kind, schema)| {
        parts.with(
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
