use xrf_collections::HashMap;
use xrf_math::Vector3d;

use crate::cform::level_cform_face::LevelCformFace;
use crate::cform::level_cform_geometry::LevelCformGeometry;

/// Compares two collision forms by the triangles the game collides with, each by where it stands, which way it faces
/// and what it is made of, in whatever order.
pub struct LevelCformComparer;

impl LevelCformComparer {
  /// The share of triangles that may be only in either: the level compiler splits and merges faces by the order it
  /// meets them in, which moves the cuts between faces and not the surface they cover.
  const FACE_SHARE: f64 = 0.03;

  /// How many steps a metre is told by: each corner is rounded to a centimetre.
  const STEPS: f32 = 100.0;

  /// How `form` differs from `reference`, in words; none where the game takes one for the other.
  pub fn list_differences(form: &LevelCformGeometry, reference: &LevelCformGeometry) -> Vec<String> {
    let mut counts: HashMap<([[i32; 3]; 3], u16), i64> = HashMap::new();

    for (form, change) in [(form, 1), (reference, -1)] {
      for face in form.get_faces() {
        *counts.entry(Self::get_key(form, face)).or_default() += change;
      }
    }

    let apart: u64 = counts.into_values().map(i64::unsigned_abs).sum();
    let total: usize = form.get_faces().len() + reference.get_faces().len();

    if apart as f64 > total as f64 * Self::FACE_SHARE {
      vec![format!("{apart} of both forms' {total} faces are in one alone")]
    } else {
      Vec::new()
    }
  }

  /// A face by its corners, whichever is the first, and its material. Their order round it stays, as a ray or a step
  /// meets a face from the front alone.
  fn get_key(form: &LevelCformGeometry, face: &LevelCformFace) -> ([[i32; 3]; 3], u16) {
    let [first, second, third]: [[i32; 3]; 3] = form.get_triangle(face).map(Self::round);

    (
      [first, second, third]
        .min([second, third, first])
        .min([third, first, second]),
      face.material,
    )
  }

  fn round(corner: Vector3d<f32>) -> [i32; 3] {
    [corner.x, corner.y, corner.z].map(|value| (value * Self::STEPS).round() as i32)
  }
}
