use xrf_collections::HashMap;
use xrf_level_source::LevelTextureReference;
use xrf_material::ParticleMaterial;
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::RenderParticlePlacement;

/// Level particle systems for the renderer.
pub struct PackedLevelParticles {
  pub library: ParticleLibrary,
  pub placements: Vec<RenderParticlePlacement>,
  /// Material of each playable effect, by name.
  pub materials: HashMap<String, ParticleMaterial>,
  pub textures: Vec<LevelTextureReference>,
}
