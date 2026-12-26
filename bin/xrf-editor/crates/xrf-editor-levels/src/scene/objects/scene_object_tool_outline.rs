use serde::Serialize;

use crate::scene::{SceneObjectOutline, SceneObjectToolDescription, SceneToolKind};

/// Object tool of a scene and its outliner rows in editor load order, so a row's position is its
/// `SceneObjectId::index`.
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
