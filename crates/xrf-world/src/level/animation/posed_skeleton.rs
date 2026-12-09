use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer::RenderModelSkeleton;
use xrf_visual::VisualTransform;

use crate::level::animation::skin_rows::SkinRows;

/// Floats one bone's transform takes: its basis' three columns, then its translation, as a bake writes them.
const FLOATS_PER_BONE: usize = VisualTransform::FLOATS;

/// One skinned object's skeleton as the renderer poses it: its binds inverted once, the matrices it stood by the
/// frame before, and where its bones stand now, for the overlay and what hangs from them.
pub(crate) struct PosedSkeleton {
  bones: usize,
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
    let bones: usize = skeleton.binds.len() / FLOATS_PER_BONE;
    let models: Vec<Mat4> = (0..bones)
      .map(|bone| Self::read_matrix(&skeleton.binds, bone * FLOATS_PER_BONE))
      .collect();

    Self {
      bones,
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
      Some(transforms) if transforms.len() == self.bones * FLOATS_PER_BONE => transforms,
      _ => &self.binds,
    };
    let posed: Vec<Mat4> = (0..self.bones)
      .map(|bone| Self::read_matrix(source, bone * FLOATS_PER_BONE))
      .collect();
    let current: Vec<[Vec4; 3]> = posed
      .iter()
      .enumerate()
      .map(|(bone, matrix)| {
        let skin: Mat4 = if hidden.contains(&(bone as u32)) {
          Mat4::ZERO
        } else {
          *matrix * self.inverse_binds[bone]
        };

        [skin.row(0), skin.row(1), skin.row(2)]
      })
      .collect();
    let previous: Vec<[Vec4; 3]> = self
      .previous
      .replace(current.clone())
      .unwrap_or_else(|| current.clone());

    // The overlay keeps drawing hidden bones: it is the only thing left saying where a hidden part sits.
    self.models = posed;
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

  /// The segments the overlay draws, child then parent, where this frame stands the joints, in model space.
  pub(crate) fn list_segments(&self) -> Vec<(Vec3, Vec3)> {
    self
      .pairs
      .iter()
      .filter_map(|(child, parent)| {
        let joint = |bone: u16| -> Option<Vec3> { Some(self.models.get(bone as usize)?.w_axis.truncate()) };

        Some((joint(*child)?, joint(*parent)?))
      })
      .collect()
  }

  /// A bone's twelve floats as a matrix: its basis' three columns, then its translation.
  fn read_matrix(values: &[f32], at: usize) -> Mat4 {
    let read = |offset: usize| -> Vec3 {
      Vec3::new(
        values.get(at + offset).copied().unwrap_or(0.0),
        values.get(at + offset + 1).copied().unwrap_or(0.0),
        values.get(at + offset + 2).copied().unwrap_or(0.0),
      )
    };

    Mat4::from_cols(
      read(0).extend(0.0),
      read(3).extend(0.0),
      read(6).extend(0.0),
      read(9).extend(1.0),
    )
  }
}
