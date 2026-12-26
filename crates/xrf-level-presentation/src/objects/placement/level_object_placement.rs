use serde::Serialize;

use crate::objects::{LevelObjectShape, LevelPlacementDetails};

/// Companion file data of a placement: its details, and its shapes in renderer space relative to the object.
///
/// A placement at a point has no shapes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelObjectPlacement {
  pub shapes: Vec<LevelObjectShape>,
  pub details: LevelPlacementDetails,
}
