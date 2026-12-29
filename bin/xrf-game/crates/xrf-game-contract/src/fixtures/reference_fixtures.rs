use xrf_game_definition::{DefinitionKind, DefinitionReference, DefinitionValue};
use xrf_game_objects::EntityName;

use crate::definition::entity_references::EntityReferences;

/// Creates an entity for each definition of kind `K` that the text `definitions` declares, of the same name.
///
/// # Panics
///
/// Panics at a definition without a name.
pub fn refer_to_all<K: DefinitionKind>(definitions: &str) -> EntityReferences<K> {
  let start: String = format!("[{}.", K::NAME);

  EntityReferences::new(
    definitions
      .lines()
      .filter_map(|line| line.strip_prefix(&start)?.strip_suffix(']'))
      // A longer path is a part of a definition.
      .filter(|name| !name.contains('.'))
      .map(|name| (EntityName::new(name), DefinitionReference::parse(name).expect("a name"))),
  )
}
