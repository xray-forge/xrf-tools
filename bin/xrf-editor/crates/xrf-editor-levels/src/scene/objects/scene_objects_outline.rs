use serde::Serialize;

use crate::scene::{SceneFinding, SceneObjectToolOutline, SceneObjectsDescription};

/// A scene's object tools' objects as the outliner lists them, small enough for one answer however large the scene:
/// each object named, grouped and with what its filter searches, and why any tool's objects did not read. One object's
/// whole description is asked for by its id.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneObjectsOutline {
  /// The tools whose objects read, in the editor's tool order.
  pub tools: Vec<SceneObjectToolOutline>,
  /// The tools whose objects did not read, each left out of [`Self::tools`].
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
