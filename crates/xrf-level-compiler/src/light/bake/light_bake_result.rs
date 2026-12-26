use crate::light::bake::light_bake::LightBake;
use crate::light::implicit::implicit_map::ImplicitMap;
use crate::light::lightmap::atlas::lightmap_faces::LightmapFaces;
use crate::light::lightmap::atlas::lightmap_images::LightmapImages;
use crate::light::point::light_color::LightColor;
use crate::light::vertex::light_models::LightModels;

/// Baked light of a level: vertices, models and placements, lightmaps and implicit maps.
pub(crate) struct LightBakeResult {
  /// Light of each split vertex.
  pub(crate) vertices: Vec<LightColor>,
  pub(crate) models: LightModels,
  /// Lightmap page and coordinates of each face.
  pub(crate) faces: LightmapFaces,
  /// Two textures of each lightmap page.
  pub(crate) lightmaps: LightmapImages,
  /// Maps of the implicitly lit textures, such as terrain's; none at draft build quality.
  pub(crate) implicit_maps: Vec<ImplicitMap>,
  pub(crate) bake: LightBake,
}
