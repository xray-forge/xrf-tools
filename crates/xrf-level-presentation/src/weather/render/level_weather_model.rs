use xray_level::{DetailModel, DetailVertex};
use xrf_level_source::LevelTextureReference;
use xrf_math::Vector3d;
use xrf_renderer_contract::RenderWeatherModel;
use xrf_visual::{convert_vector, reverse_triangle_winding};

/// Weather detail model, such as a rain splash or thunderbolt, in the renderer's space: mesh and texture.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelWeatherModel {
  pub texture: LevelTextureReference,
  /// Three floats per vertex.
  pub positions: Vec<f32>,
  /// Two floats per vertex.
  pub uvs: Vec<f32>,
  /// Triangle list.
  pub indices: Vec<u16>,
}

impl LevelWeatherModel {
  /// Creates the model from a detail mesh and its located `texture`.
  pub fn of(model: &DetailModel, texture: LevelTextureReference) -> Self {
    let mut indices: Vec<u16> = model.indices.clone();

    reverse_triangle_winding(&mut indices);

    Self {
      indices,
      positions: model
        .vertices
        .iter()
        .map(|vertex: &DetailVertex| convert_vector(&vertex.position))
        .flat_map(|position: Vector3d| [position.x, position.y, position.z])
        .collect(),
      texture,
      uvs: model
        .vertices
        .iter()
        .flat_map(|vertex: &DetailVertex| [vertex.u, vertex.v])
        .collect(),
    }
  }
}

impl From<LevelWeatherModel> for RenderWeatherModel {
  /// Converts the model, with its texture by reference.
  fn from(model: LevelWeatherModel) -> Self {
    Self {
      texture: model.texture.reference,
      positions: model.positions,
      uvs: model.uvs,
      indices: model.indices,
    }
  }
}
