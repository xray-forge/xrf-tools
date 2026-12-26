use serde::Serialize;

use crate::scene::{SceneDrawFindingKind, SceneObjectId};

/// Scene object that is not drawn, and the reason.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneDrawFinding {
  /// Id of the scene object.
  pub object: SceneObjectId,
  /// Library object it places: a path under the objects roots, without its extension.
  pub reference: String,
  pub kind: SceneDrawFindingKind,
  pub message: String,
}
