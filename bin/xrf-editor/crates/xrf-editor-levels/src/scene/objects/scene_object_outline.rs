use serde::Serialize;

use crate::scene::SceneObjectDescription;

/// Row of the outliner: an object's name, group and the text its filter searches.
///
/// Its tool and its index in the tool's objects form its `SceneObjectId`, which queries the full
/// `SceneObjectDescription`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneObjectOutline {
  /// Name, unique within the scene.
  pub name: String,
  /// Name of its group; absent for an object of its tool's own part.
  pub group: Option<String>,
  /// Library object of a scene object, effect of a particle or section of a spawned entity, searched beside the name;
  /// absent for any other kind.
  pub placed: Option<String>,
}

impl From<&SceneObjectDescription> for SceneObjectOutline {
  fn from(object: &SceneObjectDescription) -> Self {
    Self {
      name: object.name.clone(),
      group: object.group.clone(),
      placed: object.properties.get_placed().map(str::to_owned),
    }
  }
}
