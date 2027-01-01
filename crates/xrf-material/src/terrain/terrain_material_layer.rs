/// Kind of ground that a terrain's mask lays: grass, asphalt or earth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerrainMaterialLayer {
  /// Texture that multiplies the base colour, doubled, so mid grey leaves it unchanged.
  pub detail_texture: String,
  /// Normal and gloss.
  pub normal_map_texture: String,
  /// Height; when there is no such texture, it is worked out from the normal map.
  pub height_texture: String,
}
