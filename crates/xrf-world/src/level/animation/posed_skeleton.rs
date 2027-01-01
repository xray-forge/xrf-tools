use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_visual::VisualTransform;

use crate::host::spawn::world_model_skeleton::WorldModelSkeleton;
use crate::level::animation::skin_rows::SkinRows;

/// Floats per bone transform: the three basis columns, then the translation, as a bake writes them.
const FLOATS_PER_BONE: usize = VisualTransform::FLOATS;

/// Skeleton of one skinned object as the world poses it: inverted binds, the matrices of the last frame, and the
/// current bone places for the overlay and attached objects.
pub(crate) struct PosedSkeleton {
  binds: Vec<f32>,
  inverse_binds: Vec<Mat4>,
  pairs: Vec<(u16, u16)>,
  /// Rows drawn last frame, which this frame's motion is measured from.
  previous: Option<Vec<[Vec4; 3]>>,
  /// Transform of each bone this frame, in model space; the binds before the first pose.
  models: Vec<Mat4>,
  /// Whether the last pose drew the same as the one before, so posting it again changes nothing.
  is_settled: bool,
}

impl PosedSkeleton {
  pub(crate) fn new(skeleton: &WorldModelSkeleton) -> Self {
    let models: Vec<Mat4> = skeleton.binds.as_chunks().0.iter().map(Self::read_matrix).collect();

    Self {
      inverse_binds: models.iter().map(Mat4::inverse).collect(),
      binds: skeleton.binds.clone(),
      pairs: skeleton.pairs.clone(),
      previous: None,
      models,
      is_settled: false,
    }
  }

  /// Returns this frame's skin matrices as three rows per bone, beside the last frame's (this frame's again at first).
  ///
  /// The bones stand at `transforms` in model space, or in the bind pose when those are missing or do not cover every
  /// bone. A hidden bone collapses to the origin with everything below it.
  pub(crate) fn pose(&mut self, transforms: Option<&[f32]>, hidden: &[u32]) -> SkinRows {
    let source: &[f32] = match transforms {
      Some(transforms) if transforms.len() == self.models.len() * FLOATS_PER_BONE => transforms,
      _ => &self.binds,
    };

    // The overlay still draws hidden bones, since only it then shows where they are.
    for (model, floats) in self.models.iter_mut().zip(source.as_chunks().0) {
      *model = Self::read_matrix(floats);
    }

    self.skin(hidden)
  }

  /// Works as [`Self::pose`] with bones at `bones` in model space; bones they do not cover keep their place.
  pub(crate) fn stand(&mut self, bones: &[Mat4], hidden: &[u32]) -> SkinRows {
    for (model, bone) in self.models.iter_mut().zip(bones) {
      *model = *bone;
    }

    self.skin(hidden)
  }

  /// Returns the rows for the current bone places, beside the last frame's.
  fn skin(&mut self, hidden: &[u32]) -> SkinRows {
    let current: Vec<[Vec4; 3]> = self
      .models
      .iter()
      .zip(&self.inverse_binds)
      .zip(0_u32..)
      .map(|((model, inverse_bind), bone)| {
        let skin: Mat4 = if hidden.contains(&bone) {
          Mat4::ZERO
        } else {
          *model * *inverse_bind
        };

        [skin.row(0), skin.row(1), skin.row(2)]
      })
      .collect();
    let previous: Vec<[Vec4; 3]> = self
      .previous
      .replace(current.clone())
      .unwrap_or_else(|| current.clone());

    self.is_settled = previous == current;

    SkinRows { current, previous }
  }

  /// Returns this frame's transform of `bone` in model space; `None` past the skeleton.
  pub(crate) fn get_bone(&self, bone: usize) -> Option<Mat4> {
    self.models.get(bone).copied()
  }

  /// Returns whether the last pose drew the same as the one before, so posing it again changes nothing.
  pub(crate) fn is_settled(&self) -> bool {
    self.is_settled
  }

  /// Iterates the overlay's segments, child then parent, for the object at `place`.
  pub(crate) fn iter_segments(&self, place: Mat4) -> impl Iterator<Item = (Vec3, Vec3)> {
    let joint = move |bone: u16| -> Option<Vec3> {
      let model: &Mat4 = self.models.get(usize::from(bone))?;

      Some(place.transform_point3(model.w_axis.truncate()))
    };

    self
      .pairs
      .iter()
      .filter_map(move |(child, parent)| Some((joint(*child)?, joint(*parent)?)))
  }

  /// Reads a bone's floats as a matrix: the three basis columns, then the translation.
  fn read_matrix(floats: &[f32; FLOATS_PER_BONE]) -> Mat4 {
    let [ix, iy, iz, jx, jy, jz, kx, ky, kz, x, y, z] = *floats;

    Mat4::from_cols(
      Vec4::new(ix, iy, iz, 0.0),
      Vec4::new(jx, jy, jz, 0.0),
      Vec4::new(kx, ky, kz, 0.0),
      Vec4::new(x, y, z, 1.0),
    )
  }
}
