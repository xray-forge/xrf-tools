use serde::{Deserialize, Serialize};

use crate::entities::level_entity_conversion::LevelEntityConversion;

/// What the decompile read but left out of the scene, with why.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneFinding {
  /// The compiled file holding it, such as `level.spawn`, or the path under its library's root of an object library's
  /// file that could not be used.
  pub file: String,
  /// Its name there, such as an entity's, or the library file's name.
  pub object: String,
  pub reason: String,
}

impl LevelSceneFinding {
  /// The finding on the entity `object` of `level.spawn`.
  pub(crate) fn of_entity(object: String, reason: String) -> Self {
    Self {
      file: String::from(LevelEntityConversion::SPAWN_FILE_NAME),
      object,
      reason,
    }
  }
}
