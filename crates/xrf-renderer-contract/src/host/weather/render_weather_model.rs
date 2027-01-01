/// Model drawn by the weather, the rain's splash or a bolt of lightning, with its texture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderWeatherModel {
  pub texture: String,
  /// Vertex positions in engine space, three floats each.
  pub positions: Vec<f32>,
  /// Texture coordinates, two floats a vertex.
  pub uvs: Vec<f32>,
  /// Triangle list.
  pub indices: Vec<u16>,
}
