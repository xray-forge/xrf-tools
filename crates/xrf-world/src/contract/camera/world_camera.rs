use serde::{Deserialize, Serialize};

/// Camera of a viewport, as its consumer describes it.
///
/// Described again with the same start, a camera keeps its current place and takes only the other values.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum WorldCamera {
  /// Free camera, turned by dragging and moved by keys.
  Fly {
    /// Start position, restored on reset.
    position: [f32; 3],
    /// Point the camera looks at from its start.
    target: [f32; 3],
    /// Vertical field of view, in degrees.
    field_of_view: f32,
    near: f32,
    far: f32,
    /// Walking speed, in metres per second.
    speed: f32,
    /// Speed multiplier while the boost key is held.
    boost: f32,
    /// Turn per CSS pixel dragged, in radians.
    sensitivity: f32,
  },
  /// Camera orbiting a target, as in a model or texture preview.
  Orbit {
    /// Start position, restored on reset.
    position: [f32; 3],
    /// Point the camera looks at and turns around.
    target: [f32; 3],
    /// Vertical field of view, in degrees.
    field_of_view: f32,
    near: f32,
    far: f32,
  },
}

impl WorldCamera {
  /// Returns the start position and the target.
  pub fn get_start(&self) -> ([f32; 3], [f32; 3]) {
    match *self {
      Self::Fly { position, target, .. } | Self::Orbit { position, target, .. } => (position, target),
    }
  }

  /// Returns the vertical field of view in degrees, and the near and far planes.
  pub fn get_lens(&self) -> (f32, f32, f32) {
    match *self {
      Self::Fly {
        field_of_view,
        near,
        far,
        ..
      }
      | Self::Orbit {
        field_of_view,
        near,
        far,
        ..
      } => (field_of_view, near, far),
    }
  }
}
