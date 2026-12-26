use serde::Serialize;

use crate::scene::SceneToolKind;

/// Number of a tool's objects marked by a helper in a scene, including spawn points drawn only as their model.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneHelperToolCount {
  pub tool: SceneToolKind,
  pub count: u32,
}
