use serde::Serialize;

use crate::scene::{SceneFinding, SceneObjectDescription, SceneObjectId, SceneObjectToolDescription};

/// Typed objects of a scene's object tools: every tool with a part or a group member, and a finding for each that did
/// not read.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneObjectsDescription {
  /// Tools whose objects read, in the editor's tool order.
  pub tools: Vec<SceneObjectToolDescription>,
  /// Findings of the tools whose objects, or whose own part alone, did not read.
  pub findings: Vec<SceneFinding>,
}

impl SceneObjectsDescription {
  /// Returns the object `id` names, or `None` when the scene has no such object.
  pub(crate) fn find(&self, id: &SceneObjectId) -> Option<&SceneObjectDescription> {
    self
      .tools
      .iter()
      .find(|tool| tool.tool == id.tool)?
      .objects
      .get(id.index as usize)
  }
}
