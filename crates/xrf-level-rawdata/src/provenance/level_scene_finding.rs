use serde::{Deserialize, Serialize};

use crate::entities::level_entity_conversion::LevelEntityConversion;

/// Item a decompile or build left out, with the reason.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneFinding {
  /// Compiled file holding it, such as `level.spawn`, or for an unused library file its path under the library's root.
  pub file: String,
  /// Name of the item there, such as an entity's, or the library file's name.
  pub object: String,
  pub reason: String,
}

impl LevelSceneFinding {
  /// Creates a finding on the entity `object` of `level.spawn`.
  pub(crate) fn of_entity(object: String, reason: String) -> Self {
    Self {
      file: String::from(LevelEntityConversion::SPAWN_FILE_NAME),
      object,
      reason,
    }
  }
}
