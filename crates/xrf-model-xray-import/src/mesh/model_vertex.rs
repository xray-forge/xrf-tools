use bytemuck::{Pod, Zeroable};
use xrf_error::{XrfError, XrfResult};
use xrf_mesh::MeshSkin;

use crate::model_space::ModelSpace;

/// Vertex of a written model, with everything that tells one from another.
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct ModelVertex {
  pub(crate) position: [f32; 3],
  pub(crate) normal: [f32; 3],
  pub(crate) texture_coordinates: [f32; 2],
  /// Bones and their weights, all zero in a part no bone moves.
  pub(crate) joints: [u16; MeshSkin::LINKS],
  pub(crate) weights: [f32; MeshSkin::LINKS],
}

impl ModelVertex {
  pub(crate) const LINKS: usize = MeshSkin::LINKS;

  /// Largest error of the sum of a vertex's weights, which is more than their rounding in any of X-Ray's formats.
  const WEIGHT_SUM_TOLERANCE: f32 = 1e-3;

  /// Lowest weight that rounding explains: the fourth is what the other three leave of one, and some models have those
  /// rounded to two decimals, each off by 0.005 at most.
  const LOWEST_WEIGHT: f32 = -0.015;

  /// Creates a vertex no bone moves, from a place and a unit normal in the renderer's space.
  ///
  /// # Errors
  ///
  /// Returns an error when the position is not finite, which glTF cannot hold.
  pub(crate) fn new(position: [f32; 3], normal: [f32; 3], texture_coordinates: [f32; 2]) -> XrfResult<Self> {
    if !position.iter().all(|it| it.is_finite()) {
      return Err(XrfError::invalid("a vertex has a position that is not a number"));
    }

    Ok(Self {
      position: ModelSpace::turn_vector(position),
      normal: ModelSpace::turn_vector(normal),
      texture_coordinates,
      ..Self::default()
    })
  }

  /// Binds the vertex to its bones, each named once and bone 0 in every unused link, as glTF requires.
  ///
  /// # Errors
  ///
  /// Returns an error when the weights do not sum to one, or one is lower than rounding explains.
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
    if !((sum - 1.0).abs() <= Self::WEIGHT_SUM_TOLERANCE && weights.iter().all(|it| *it >= Self::LOWEST_WEIGHT)) {
      return Err(XrfError::invalid(format!(
        "a vertex has the bone weights {weights:?}, which are not shares of one"
      )));
    }

    for (joint, weight) in joints.iter_mut().zip(&mut weights) {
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
}
