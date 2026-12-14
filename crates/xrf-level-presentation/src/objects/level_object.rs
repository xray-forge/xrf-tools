use serde::Serialize;
use xrf_math::Vector3d;
use xrf_visual::VisualTransform;

use crate::objects::{
  LevelObjectId, LevelObjectKind, LevelObjectLight, LevelObjectPatrol, LevelObjectPatrolPoint, LevelObjectPlacement,
  LevelObjectShape, LevelObjectSpawn, LevelObjectVolume,
};

/// Discrete thing placed in a level: kind, transform, parent and source data.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelObject {
  pub id: LevelObjectId,
  pub kind: LevelObjectKind,
  pub name: String,
  /// `XFORM` in renderer space; shapes are relative to it.
  pub transform: VisualTransform,
  /// Parent object, listed before it, as a path is for its points.
  pub parent: Option<LevelObjectId>,
  /// Spawn data, for spawned objects.
  pub spawn: Option<LevelObjectSpawn>,
  /// Covered space, for logic volumes.
  pub volume: Option<LevelObjectVolume>,
  /// Points and links, for patrol paths.
  pub patrol: Option<LevelObjectPatrol>,
  /// Spawn data, for patrol points.
  pub patrol_point: Option<LevelObjectPatrolPoint>,
  /// Companion file data, for placements.
  pub placement: Option<LevelObjectPlacement>,
  /// Bundle data, for static lights.
  pub light: Option<LevelObjectLight>,
}

impl LevelObject {
  /// Creates an object with only its kind, name and transform.
  pub fn new(id: LevelObjectId, kind: LevelObjectKind, name: String, transform: VisualTransform) -> Self {
    Self {
      id,
      kind,
      name,
      transform,
      parent: None,
      spawn: None,
      volume: None,
      patrol: None,
      patrol_point: None,
      placement: None,
      light: None,
    }
  }

  /// Returns the shapes of a logic volume or space-covering placement in its own space; `None` for point and path
  /// objects.
  pub fn get_shapes(&self) -> Option<&[LevelObjectShape]> {
    match (&self.volume, &self.placement) {
      (Some(volume), _) => Some(&volume.shapes),
      (None, Some(placement)) if !placement.shapes.is_empty() => Some(&placement.shapes),
      _ => None,
    }
  }

  /// Converts an engine-space vector to renderer space by mirroring `z`.
  pub(crate) fn convert_to_renderer_space(vector: &Vector3d) -> Vector3d {
    Vector3d::new(vector.x, vector.y, -vector.z)
  }
}
