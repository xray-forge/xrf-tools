use xrf_collections::BTreeMap;
use xrf_definition::DefinitionKindParts;
use xrf_ltx_schema::LtxSchemaSet;

use crate::read::definition_part::DefinitionPart;
use crate::read::definition_type::DefinitionType;
use crate::schema::definition_kind::DefinitionKind;
use crate::schema::definition_kind_schema::DefinitionKindSchema;

/// Kinds of definition a game reads. A loader is given them before any file, as the parts of a kind tell where the name
/// in a header ends.
#[derive(Clone, Debug, Default)]
pub struct DefinitionKinds {
  kinds: BTreeMap<&'static str, DefinitionKindSchema>,
  /// Schemas of the kinds that have no type here, since another reader takes them.
  schemas: LtxSchemaSet,
}

impl DefinitionKinds {
  /// Adds the kind of `T`.
  #[must_use]
  pub fn with<T: DefinitionType>(mut self) -> Self {
    let name: &'static str = <T::Kind as DefinitionKind>::NAME;

    self.kinds.insert(
      name,
      DefinitionKindSchema {
        name,
        schema: <T as DefinitionPart>::describe(),
        built_in: <T::Kind as DefinitionKind>::list_built_in(),
        wider: <T::Kind as DefinitionKind>::get_wider(),
      },
    );

    self
  }

  /// Adds the kinds that `schemas` govern. A loader knows them, and another reader takes their definitions.
  #[must_use]
  pub fn with_schemas(mut self, schemas: &LtxSchemaSet) -> Self {
    for (name, schema) in schemas.iter() {
      self.schemas.insert(name, schema.clone());
    }

    self
  }

  /// Returns the schemas of the kinds that another reader takes.
  pub fn get_schemas(&self) -> &LtxSchemaSet {
    &self.schemas
  }

  /// Returns the kinds that have a type, by name.
  pub fn list(&self) -> Vec<DefinitionKindSchema> {
    self.kinds.values().cloned().collect()
  }

  /// Returns whether `kind` names one of them, with a type or a schema.
  pub fn contains(&self, kind: &str) -> bool {
    self.kinds.contains_key(kind) || self.schemas.find_kind(kind).is_some()
  }

  /// Returns the names of the kinds, those with a type first.
  pub(crate) fn list_names(&self) -> impl Iterator<Item = &str> {
    self
      .kinds
      .keys()
      .copied()
      .chain(self.schemas.list_kinds().map(|(kind, _)| kind))
  }

  /// Returns the parts of each kind, by which a header's name is told from the path after it.
  pub fn collect_parts(&self) -> DefinitionKindParts {
    self
      .kinds
      .values()
      .fold(DefinitionKindParts::from(&self.schemas), |parts, kind| {
        parts
          .with(kind.name, kind.schema.list_parts())
          .with_calls(kind.name, kind.schema.list_call_places())
      })
  }
}
