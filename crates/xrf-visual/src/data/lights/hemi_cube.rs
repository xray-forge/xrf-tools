use serde::{Deserialize, Serialize};

/// Sky and light reaching a dynamic object from each side, `CROS_impl::hemi_cube`.
///
/// The faces are `+x`, `+y`, `+z`, then `-x`, `-y`, `-z`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HemiCube {
  pub faces: [f32; 6],
}

impl HemiCube {
  /// Number of faces.
  pub const FACES: usize = 6;

  /// Adds `scale` times each component of `direction` to the face it points toward on that axis, `accum_hemi`.
  pub fn accumulate(&mut self, direction: &[f32; 3], scale: f32) {
    for (axis, component) in direction.iter().enumerate() {
      if *component > 0.0 {
        self.faces[axis] += component * scale;
      } else {
        self.faces[axis + 3] -= component * scale;
      }
    }
  }

  /// Returns the opposite face.
  pub const fn opposite(face: usize) -> usize {
    (face + Self::FACES / 2) % Self::FACES
  }

  /// Converts the cube between engine and renderer space by swapping the `+z` and `-z` faces.
  pub fn to_renderer_space(self) -> Self {
    let [px, py, pz, nx, ny, nz] = self.faces;

    Self {
      faces: [px, py, nz, nx, ny, pz],
    }
  }
}
