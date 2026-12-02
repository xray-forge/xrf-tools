use serde::Serialize;
use xrf_math::Vector3d;
use xrf_visual::convert_vector;

use crate::parts::LevelStartOrigin;

/// Renderer-space camera start of a level: an actor's eye where the game places one.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelStart {
  /// Camera position.
  pub position: Vector3d,
  /// Horizontal view direction.
  pub direction: Vector3d,
  /// Source of the start, used only in logs.
  #[serde(skip)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  pub origin: LevelStartOrigin,
}

impl LevelStart {
  /// Creates a renderer-space start at engine-space `eye`, facing `heading` as `CActor::MoveActor` turns it.
  pub(crate) fn of(eye: &Vector3d, heading: f32, origin: LevelStartOrigin) -> Self {
    Self {
      direction: convert_vector(&Vector3d::new(-heading.sin(), 0.0, heading.cos())),
      origin,
      position: convert_vector(eye),
    }
  }
}
