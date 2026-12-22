use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::RenderModelSkeleton;
use xrf_visual::VisualTransform;

use crate::level::animation::skin_rows::SkinRows;

/// Floats one bone's transform takes: its basis' three columns, then its translation, as a bake writes them.
const FLOATS_PER_BONE: usize = VisualTransform::FLOATS;

/// One skinned object's skeleton as the renderer poses it: its binds inverted once, the matrices it stood by the
/// frame before, and where its bones stand now, for the overlay and what hangs from them.
pub(crate) struct PosedSkeleton {
  binds: Vec<f32>,
  inverse_binds: Vec<Mat4>,
  pairs: Vec<(u16, u16)>,
  /// The rows the last frame drew with, which this frame's motion is measured from.
  previous: Option<Vec<[Vec4; 3]>>,
  /// Each bone's transform this frame, in model space; the binds before the first pose.
  models: Vec<Mat4>,
  /// Whether the last pose drew as the one before it, so posting it again changes nothing.
  is_settled: bool,
}

impl PosedSkeleton {
  pub(crate) fn new(skeleton: &RenderModelSkeleton) -> Self {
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

  /// This frame's skin matrices as three rows a bone, from each bind to where `transforms` stand the bones in model
  /// space, or the bind pose without them or where they do not cover every bone; a hidden bone collapses everything
  /// hanging from it to the origin. Gives the last frame's rows beside them, this frame's again on the first.
  pub(crate) fn pose(&mut self, transforms: Option<&[f32]>, hidden: &[u32]) -> SkinRows {
    let source: &[f32] = match transforms {
      Some(transforms) if transforms.len() == self.models.len() * FLOATS_PER_BONE => transforms,
      _ => &self.binds,
    };

    // The overlay keeps drawing hidden bones: it is the only thing left saying where a hidden part sits.
    for (model, floats) in self.models.iter_mut().zip(source.as_chunks().0) {
      *model = Self::read_matrix(floats);
    }

    self.skin(hidden)
  }

  /// As [`Self::pose`], its bones where `bones` stand them in model space; those they do not cover stay.
  pub(crate) fn stand(&mut self, bones: &[Mat4], hidden: &[u32]) -> SkinRows {
    for (model, bone) in self.models.iter_mut().zip(bones) {
      *model = *bone;
    }

    self.skin(hidden)
  }

  /// This frame's rows of the bones where they stand now, beside the last frame's.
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

  /// Where this frame stands `bone`, in model space; none past the skeleton.
  pub(crate) fn get_bone(&self, bone: usize) -> Option<Mat4> {
    self.models.get(bone).copied()
  }

  /// Whether the last pose drew as the one before it: until it is asked another, posing it again changes nothing.
  pub(crate) fn is_settled(&self) -> bool {
    self.is_settled
  }

  /// The segments the overlay draws, child then parent, where this frame stands the joints, the object at `place`.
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

  /// A bone's floats as a matrix: its basis' three columns, then its translation.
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
