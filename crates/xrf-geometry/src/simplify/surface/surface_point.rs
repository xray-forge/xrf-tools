use xrf_math::glam::{Vec2, Vec3};

use crate::mesh::mesh_vertex::MeshVertex;
use crate::simplify::level_tolerance::LevelTolerance;

/// The point of a face nearest some position, by its share of each corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SurfacePoint {
  /// Each corner's share, summing to one.
  pub(crate) shares: [f32; 3],
  pub(crate) position: Vec3,
}

impl SurfacePoint {
  /// Finds the point of the triangle `corners` nearest `place` (Ericson, "Real-Time Collision Detection", 5.1.5).
  pub(crate) fn nearest([a, b, c]: [Vec3; 3], place: Vec3) -> Self {
    let (ab, ac): (Vec3, Vec3) = (b - a, c - a);
    let [(d1, d2), (d3, d4), (d5, d6)]: [(f32, f32); 3] =
      [a, b, c].map(|corner| (ab.dot(place - corner), ac.dot(place - corner)));
    let (va, vb, vc): (f32, f32, f32) = (d3 * d6 - d5 * d4, d5 * d2 - d1 * d6, d1 * d4 - d3 * d2);
    let shares: [f32; 3] = if d1 <= 0.0 && d2 <= 0.0 {
      [1.0, 0.0, 0.0]
    } else if d3 >= 0.0 && d4 <= d3 {
      [0.0, 1.0, 0.0]
    } else if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
      let along: f32 = d1 / (d1 - d3);

      [1.0 - along, along, 0.0]
    } else if d6 >= 0.0 && d5 <= d6 {
      [0.0, 0.0, 1.0]
    } else if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
      let along: f32 = d2 / (d2 - d6);

      [1.0 - along, 0.0, along]
    } else if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
      let along: f32 = (d4 - d3) / ((d4 - d3) + (d5 - d6));

      [0.0, 1.0 - along, along]
    } else {
      let whole: f32 = 1.0 / (va + vb + vc);

      [1.0 - (vb + vc) * whole, vb * whole, vc * whole]
    };

    Self {
      shares,
      position: a * shares[0] + b * shares[1] + c * shares[2],
    }
  }

  /// Returns the deviation of `vertex` from this point of the face `corners`, as a share of `tolerance`: the worst of
  /// its distance, its texture's slide, its normal and its bones' weights. `texture_scale` is the length of a texture
  /// unit on the surface around the vertex.
  pub(crate) fn get_deviation(
    &self,
    corners: [&MeshVertex; 3],
    vertex: &MeshVertex,
    texture_scale: f32,
    tolerance: &LevelTolerance,
  ) -> f32 {
    let mut texture: Vec2 = -Vec2::from(vertex.texture_coordinate);
    let mut normal: Vec3 = Vec3::ZERO;

    for (corner, share) in corners.iter().zip(self.shares) {
      texture += Vec2::from(corner.texture_coordinate) * share;
      normal += Vec3::from(corner.normal) * share;
    }

    // Coordinates whole tiles apart draw the same texel.
    let slide: Vec2 = texture - texture.round();
    let turn: Vec3 = normal.normalize_or_zero() - Vec3::from(vertex.normal);

    (self.position.distance(Vec3::from(vertex.position)) / tolerance.distance)
      .max(slide.length() * texture_scale / tolerance.distance)
      .max(turn.length() / tolerance.normal)
      .max(self.get_weight_difference(corners, vertex) / tolerance.weight)
  }

  /// Returns the share of `vertex`'s weight that follows other bones than this point of the face `corners` does; zero
  /// for a vertex without bones.
  fn get_weight_difference(&self, corners: [&MeshVertex; 3], vertex: &MeshVertex) -> f32 {
    if vertex.bones.is_empty() {
      return 0.0;
    }

    let weight_of = |of: &MeshVertex, bone: u16| -> f32 {
      of.bones
        .iter()
        .filter(|other| other.bone == bone)
        .map(|other| other.weight)
        .sum()
    };
    let shared: f32 = vertex
      .bones
      .iter()
      .enumerate()
      // A vertex may list one bone twice, the copy without weight.
      .filter(|(index, bone)| vertex.bones[..*index].iter().all(|other| other.bone != bone.bone))
      .map(|(_, bone)| {
        let blended: f32 = corners
          .iter()
          .zip(self.shares)
          .map(|(corner, share)| weight_of(corner, bone.bone) * share)
          .sum();

        weight_of(vertex, bone.bone).min(blended)
      })
      .sum();

    1.0 - shared
  }
}
