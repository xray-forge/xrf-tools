use serde::Serialize;

use crate::scene::{SceneObjectOutline, SceneObjectToolDescription, SceneToolKind};

/// One object tool of a scene and its objects as the outliner lists them, in editor load order: each at its index, so
/// an object's place is its `SceneObjectId::index`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneObjectToolOutline {
  pub tool: SceneToolKind,
  pub objects: Vec<SceneObjectOutline>,
}

impl From<&SceneObjectToolDescription> for SceneObjectToolOutline {
  fn from(tool: &SceneObjectToolDescription) -> Self {
    Self {
      tool: tool.tool,
      objects: tool.objects.iter().map(SceneObjectOutline::from).collect(),
    }
  }
}
