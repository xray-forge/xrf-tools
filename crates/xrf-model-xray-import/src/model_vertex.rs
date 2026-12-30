use bytemuck::{Pod, Zeroable};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;
use xrf_visual::VisualSkin;

use crate::model_space::ModelSpace;

/// Vertex of a written model, with everything that tells one from another.
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct ModelVertex {
  pub(crate) position: [f32; 3],
  pub(crate) normal: [f32; 3],
  pub(crate) texture_coordinates: [f32; 2],
  /// Bones and their weights, all zero in a part no bone moves.
  pub(crate) joints: [u16; VisualSkin::LINKS],
  pub(crate) weights: [f32; VisualSkin::LINKS],
}

impl ModelVertex {
  pub(crate) const LINKS: usize = VisualSkin::LINKS;

  /// How far weights may be from what they should be, which is more than their rounding in any of X-Ray's formats.
  const WEIGHT_TOLERANCE: f32 = 1e-3;

  /// Creates a vertex no bone moves, from a place and a direction in the renderer's space.
  ///
  /// # Errors
  ///
  /// Returns an error when a number is not finite or the normal has no length, which glTF cannot hold.
  pub(crate) fn new(position: [f32; 3], normal: [f32; 3], texture_coordinates: [f32; 2]) -> XrfResult<Self> {
    if !position.iter().all(|it| it.is_finite()) {
      return Err(XrfError::invalid("a vertex has a position that is not a number"));
    }

    Ok(Self {
      position: ModelSpace::turn_vector(position),
      normal: ModelSpace::turn_vector(Self::normalize(normal)?),
      texture_coordinates,
      ..Self::default()
    })
  }

  /// Binds the vertex to its bones, each named once and bone 0 in every unused link, as glTF requires.
  ///
  /// # Errors
  ///
  /// Returns an error when the weights do not sum to one.
  pub(crate) fn with_links(
    mut self,
    mut joints: [u16; Self::LINKS],
    mut weights: [f32; Self::LINKS],
  ) -> XrfResult<Self> {
    for link in 1..Self::LINKS {
      if let Some(earlier) = (0..link).find(|it| joints[*it] == joints[link]) {
        weights[earlier] += weights[link];
        weights[link] = 0.0;
      }
    }

    let sum: f32 = weights.iter().sum();

    // Written so that a sum or a weight that is not a number is refused too.
    if !((sum - 1.0).abs() <= Self::WEIGHT_TOLERANCE && weights.iter().all(|it| *it >= -Self::WEIGHT_TOLERANCE)) {
      return Err(XrfError::invalid(format!(
        "a vertex has the bone weights {weights:?}, which are not shares of one"
      )));
    }

    for (joint, weight) in joints.iter_mut().zip(&mut weights) {
      // The last weight is stored as what the others leave of one, so rounding can take it below zero.
      if *weight <= 0.0 {
        *joint = 0;
        *weight = 0.0;
      }
    }

    let sum: f32 = weights.iter().sum();

    self.joints = joints;
    self.weights = weights.map(|it| it / sum);

    Ok(self)
  }

  /// Returns the vertex bit by bit, which is how two are compared.
  pub(crate) fn to_bits(self) -> [u32; 14] {
    bytemuck::cast(self)
  }

  /// Returns a normal at unit length, as glTF requires.
  fn normalize(normal: [f32; 3]) -> XrfResult<[f32; 3]> {
    let Vector3d { x, y, z } = Vector3d::from(normal).normalize_or_zero();

    match [x, y, z] {
      unit if unit.iter().all(|it| it.is_finite()) && unit != [0.0; 3] => Ok(unit),
      _ => Err(XrfError::invalid("a vertex has a normal without a direction")),
    }
  }
}
