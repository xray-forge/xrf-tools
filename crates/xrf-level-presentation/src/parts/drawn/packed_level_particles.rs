use xrf_collections::HashMap;
use xrf_level_source::LevelTextureReference;
use xrf_material::XraySurfaceDescriptor;
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::RenderParticlePlacement;

/// Level particle systems for the renderer.
pub struct PackedLevelParticles {
  pub library: ParticleLibrary,
  pub placements: Vec<RenderParticlePlacement>,
  /// Surface of each playable effect, by name.
  pub surfaces: HashMap<String, XraySurfaceDescriptor>,
  pub textures: Vec<LevelTextureReference>,
}
