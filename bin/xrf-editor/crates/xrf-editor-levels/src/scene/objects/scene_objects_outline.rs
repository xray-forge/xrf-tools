use serde::Serialize;

use crate::scene::{SceneFinding, SceneObjectToolOutline, SceneObjectsDescription};

/// Outliner rows of a scene's object tools, small enough to send at once for a scene of any size.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneObjectsOutline {
  /// Tools whose objects read, in the editor's tool order.
  pub tools: Vec<SceneObjectToolOutline>,
  /// Findings of the tools whose objects, or whose own part alone, did not read.
  pub findings: Vec<SceneFinding>,
}

impl From<&SceneObjectsDescription> for SceneObjectsOutline {
  fn from(described: &SceneObjectsDescription) -> Self {
    Self {
      tools: described.tools.iter().map(SceneObjectToolOutline::from).collect(),
      findings: described.findings.clone(),
    }
  }
}
