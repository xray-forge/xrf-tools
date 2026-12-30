use xrf_definition::{DefinitionLayer, DefinitionNames, DefinitionSource};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};

use crate::combat::damage_type_id::DamageTypeId;
use crate::definition::damage_types::DamageTypes;

/// Creates a table of the damage types that X-Ray's hits have, in their order.
pub fn damage_types() -> DamageTypes {
  DamageTypes::new(
    [
      "burn",
      "shock",
      "chemical",
      "radiation",
      "psychic",
      "cut",
      "bullet",
      "impact",
      "explosion",
    ]
    .map(String::from),
  )
}

/// Returns the id of the type `name` of [`damage_types`].
///
/// # Panics
///
/// Panics at a name that is not among them.
pub fn damage_type(name: &str) -> DamageTypeId {
  damage_types().find(name).expect("a damage type")
}

/// Returns the names of [`damage_types`], for a loader whose definitions refer to them.
pub fn damage_type_names() -> DefinitionNames {
  let headers: String = damage_types()
    .iter()
    .map(|(_, name)| format!("[damage_type.{name}]\n"))
    .collect();

  DefinitionLoader::new(
    DefinitionKinds::default(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("damage_types.ltx"),
        bytes: headers.into_bytes(),
      }],
    }],
  )
  .collect_names()
}
