use serde::Serialize;
use xrf_visual::VisualBounds;

use crate::scene::SceneDrawFinding;

/// Extent of a drawn scene, and a finding for each scene object not drawn.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneDrawDescription {
  /// Extent of the drawn objects' placed mesh boxes, in renderer space; absent when the scene draws no object.
  pub bounds: Option<VisualBounds>,
  /// Scene objects not drawn, in scene object order.
  pub findings: Vec<SceneDrawFinding>,
}
