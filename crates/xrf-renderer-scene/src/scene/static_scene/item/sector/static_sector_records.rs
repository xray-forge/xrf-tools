use std::sync::Arc;

use xrf_material::Material;
use xrf_math::Aabb;
use xrf_math::glam::Vec4;

use crate::scene::static_scene::item::sector::static_surface_descriptor::StaticSurfaceDescriptor;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;
use crate::scene::static_scene::item::static_swaying_place::StaticSwayingPlace;
use crate::scene::texture::streaming::texture_streaming_bounds::TextureStreamingBounds;

/// Records of a sector, built on a loader thread (`StaticSectorBuilder`), so adding it only moves them to their ranges.
pub struct StaticSectorRecords {
  /// Index of the sector in the level.
  pub sector: u32,
  /// Writer of the sector's records, whose surfaces are counted in `surfaces` from one; zero is none.
  pub writer: StaticSceneWriter<'static>,
  pub surfaces: Vec<StaticSurfaceDescriptor>,
  /// Materials that its surfaces name by index.
  pub materials: Arc<[Material]>,
  pub swaying: Vec<StaticSwayingPlace>,
  /// Bounds by which the streamer finds how near its textures are seen.
  pub streaming_bounds: Vec<TextureStreamingBounds>,
  /// World box around all it draws, `None` where it draws nothing.
  pub bounds: Option<Aabb>,
  /// World sphere around all it draws.
  pub sphere: Vec4,
}
