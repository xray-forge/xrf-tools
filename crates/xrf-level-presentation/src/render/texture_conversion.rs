use xrf_level_source::LevelTextureReference;
use xrf_renderer_host::ResolvedTexture;

/// Converts a level's texture reference into the resolved reference the renderer's texture resolver reads.
pub fn convert_texture_reference(texture: &LevelTextureReference) -> ResolvedTexture {
  ResolvedTexture {
    reference: texture.reference.clone(),
    logical_path: texture.logical_path.clone(),
  }
}
