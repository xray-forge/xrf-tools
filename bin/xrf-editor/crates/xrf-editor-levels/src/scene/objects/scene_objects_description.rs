use serde::Serialize;

use crate::scene::{SceneFinding, SceneObjectDescription, SceneObjectId, SceneObjectToolDescription};

/// A scene's object tools' typed objects: every tool with a part or a group member, and why any tool's objects did
/// not read.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneObjectsDescription {
  /// The tools whose objects read, in the editor's tool order.
  pub tools: Vec<SceneObjectToolDescription>,
  /// The tools whose objects did not read, each left out of [`Self::tools`].
  pub findings: Vec<SceneFinding>,
}

impl SceneObjectsDescription {
  /// The object `id` names, none where the scene holds no such object.
  pub(crate) fn find(&self, id: &SceneObjectId) -> Option<&SceneObjectDescription> {
    self
      .tools
      .iter()
      .find(|tool| tool.tool == id.tool)?
      .objects
      .get(id.index as usize)
      .filter(|object| object.id == *id)
  }
}
