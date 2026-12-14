use xrf_level::{DetailModel, DetailVertex};
use xrf_level_source::LevelTextureReference;
use xrf_renderer_contract::RenderWeatherModel;

/// Weather detail model, such as a rain splash or thunderbolt: mesh and texture.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelWeatherModel {
  pub texture: LevelTextureReference,
  /// Three floats per vertex, in engine space.
  pub positions: Vec<f32>,
  /// Two floats per vertex.
  pub uvs: Vec<f32>,
  /// Triangle list.
  pub indices: Vec<u16>,
}

impl LevelWeatherModel {
  /// Creates the model's mesh with `texture` located as the level locates its own.
  pub fn of(model: &DetailModel, texture: LevelTextureReference) -> Self {
    Self {
      indices: model.indices.clone(),
      positions: model
        .vertices
        .iter()
        .flat_map(|vertex: &DetailVertex| [vertex.position.x, vertex.position.y, vertex.position.z])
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
  /// Converts for the renderer, with the texture by reference.
  fn from(model: LevelWeatherModel) -> Self {
    Self {
      texture: model.texture.reference,
      positions: model.positions,
      uvs: model.uvs,
      indices: model.indices,
    }
  }
}
