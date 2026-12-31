use xrf_gltf::GltfBuilder;
use xrf_gltf::json::animation::{Interpolation, Property};
use xrf_gltf::json::{Accessor, Index};

/// Keys by which a clip moves one node.
pub struct GltfTrackFixture {
  /// `0` for the body, `1` for the lid, and `2` for the part, which is no bone.
  pub node: usize,
  pub path: Property,
  pub interpolation: Interpolation,
  pub times: Vec<f32>,
  /// Quaternions of a rotation. Of anything else, the last number is not written.
  pub values: Vec<[f32; 4]>,
}

impl Default for GltfTrackFixture {
  /// Lifts the lid from one metre to two in the time of two frames, at 30 a second.
  fn default() -> Self {
    Self {
      node: 1,
      path: Property::Translation,
      interpolation: Interpolation::Linear,
      times: vec![0.0, 2.0 / 30.0],
      values: vec![[0.0, 1.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0]],
    }
  }
}

impl GltfTrackFixture {
  pub(crate) fn push_values(&self, builder: &mut GltfBuilder) -> Index<Accessor> {
    if self.path == Property::Rotation {
      let turns: Vec<[i16; 4]> = self
        .values
        .iter()
        .map(|it| it.map(|it| (it * f32::from(i16::MAX)).round() as i16))
        .collect();

      return builder.push_key_rotations(&turns);
    }

    let vectors: Vec<[f32; 3]> = self.values.iter().map(|[x, y, z, _]| [*x, *y, *z]).collect();

    builder.push_key_translations(&vectors)
  }
}
