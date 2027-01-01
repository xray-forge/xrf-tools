use crate::host::level::particles::render_particle::RenderParticle;
use crate::host::level::particles::render_particle_effect::RenderParticleEffect;

/// Particles that the views may see this frame, in renderer space, by effect.
///
/// The renderer keeps one and passes it to every step, so a frame reuses the last one's memory.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderParticles {
  pub effects: Vec<RenderParticleEffect>,
  /// Particles of every effect, each effect's own in one run.
  pub particles: Vec<RenderParticle>,
}

impl RenderParticles {
  /// Returns the particles of `effect`, one of [`Self::effects`].
  pub fn get_particles(&self, effect: &RenderParticleEffect) -> &[RenderParticle] {
    &self.particles[effect.first as usize..][..effect.count as usize]
  }

  pub fn clear(&mut self) {
    self.effects.clear();
    self.particles.clear();
  }
}
