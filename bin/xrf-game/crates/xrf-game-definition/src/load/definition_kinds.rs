use xrf_collections::BTreeMap;
use xrf_definition::DefinitionKindParts;

use crate::read::definition_part::DefinitionPart;
use crate::read::definition_type::DefinitionType;
use crate::schema::definition_kind::DefinitionKind;
use crate::schema::definition_kind_schema::DefinitionKindSchema;

/// Kinds of definition a game reads. A loader is given them before any file, as the parts of a kind tell where the name
/// in a header ends.
#[derive(Clone, Debug, Default)]
pub struct DefinitionKinds {
  kinds: BTreeMap<&'static str, DefinitionKindSchema>,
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
      },
    );

    self
  }

  /// Returns the kinds, by name.
  pub fn list(&self) -> Vec<DefinitionKindSchema> {
    self.kinds.values().cloned().collect()
  }

  /// Returns whether `kind` names one of them.
  pub fn contains(&self, kind: &str) -> bool {
    self.kinds.contains_key(kind)
  }

  /// Returns the names of the kinds, in order.
  pub(crate) fn list_names(&self) -> impl Iterator<Item = &'static str> {
    self.kinds.keys().copied()
  }

  /// Returns the parts of each kind, by which a header's name is told from the path after it.
  pub(crate) fn collect_parts(&self) -> DefinitionKindParts {
    self.kinds.values().fold(DefinitionKindParts::default(), |parts, kind| {
      parts.with(kind.name, kind.schema.list_parts())
    })
  }
}
