use std::sync::Arc;

use crate::host::level::particles::render_particle_simulation::RenderParticleSimulation;
use crate::host::level::particles::render_particle_sprite::RenderParticleSprite;

/// Particles of a level: the simulation that moves them, and the sprites its effects draw with.
pub struct RenderLevelParticles {
  pub simulation: Arc<dyn RenderParticleSimulation>,
  /// Sprites that [`RenderParticleEffect::sprite`](crate::RenderParticleEffect::sprite) counts in.
  pub sprites: Vec<RenderParticleSprite>,
}
