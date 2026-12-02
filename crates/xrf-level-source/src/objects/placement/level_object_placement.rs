use serde::Serialize;

use crate::objects::{LevelObjectShape, LevelPlacementDetails};

/// Companion file data of a placement: its shapes in renderer space relative to the object, none at a point, and its
/// file details.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelObjectPlacement {
  pub shapes: Vec<LevelObjectShape>,
  pub details: LevelPlacementDetails,
}
