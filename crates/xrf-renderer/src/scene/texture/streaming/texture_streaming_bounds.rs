use xrf_math::glam::{Vec2, Vec4};

/// Part of a level with one surface, as the streamer sees it: where it lies and how densely its textures repeat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextureStreamingBounds {
  /// World bounding sphere, as centre and radius.
  pub sphere: Vec4,
  /// Least units of each base coordinate per metre over its triangles (`StaticUvDensity`).
  pub uv_density: Vec2,
  /// Row in the scene's surfaces, or its number in a sector still being built (`StaticSectorRecords`).
  pub surface: u32,
}
