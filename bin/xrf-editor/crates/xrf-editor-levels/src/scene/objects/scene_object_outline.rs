use serde::Serialize;

use crate::scene::SceneObjectDescription;

/// One object of a scene's object tool as the outliner lists it: what names it and what its filter searches. Its tool
/// and index are its `SceneObjectId`, by which the inspector asks for the rest (`SceneObjectDescription`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneObjectOutline {
  /// Its place in its tool's objects, in editor load order.
  pub index: u32,
  /// Unique within the scene.
  pub name: String,
  /// The name of the group it belongs to; none for an object of its tool's own part.
  pub group: Option<String>,
  /// What it places, searched beside its name: the library object of a scene object, the effect of a particle, the
  /// section of a spawned entity; none for any other kind.
  pub placed: Option<String>,
}

impl From<&SceneObjectDescription> for SceneObjectOutline {
  fn from(object: &SceneObjectDescription) -> Self {
    Self {
      index: object.id.index,
      name: object.name.clone(),
      group: object.group.clone(),
      placed: object.properties.get_placed().map(str::to_owned),
    }
  }
}
