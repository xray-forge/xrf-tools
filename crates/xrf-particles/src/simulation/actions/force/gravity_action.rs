use xrf_math::glam::Vec3;

use crate::data::actions::force::particle_action_gravity::ParticleActionGravity;
use crate::simulation::actions::particle_action_step::ParticleActionStep;
use crate::simulation::pool::particle_pool::ParticlePool;

/// `PAGravity`: a constant acceleration. Its direction ignores the effect's placement: `Transform` does nothing.
pub(crate) struct GravityAction {
  direction: Vec3,
}

impl GravityAction {
  pub(crate) fn execute(&self, pool: &mut ParticlePool, step: &ParticleActionStep<'_>) {
    let delta: Vec3 = self.direction * step.dt;

    for m in pool.get_particles_mut() {
      m.velocity += delta;
    }
  }
}

impl From<&ParticleActionGravity> for GravityAction {
  fn from(action: &ParticleActionGravity) -> Self {
    Self {
      direction: Vec3::from(&action.direction),
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::glam::Vec3;

  use super::GravityAction;
  use crate::simulation::actions::particle_action_step::ParticleActionStep;
  use crate::simulation::particle_engine_profile::ParticleEngineProfile;
  use crate::simulation::pool::particle::Particle;
  use crate::simulation::pool::particle_pool::ParticlePool;

  #[test]
  fn adds_the_direction_times_the_step() {
    let profile: ParticleEngineProfile = ParticleEngineProfile::default();
    let mut pool: ParticlePool = ParticlePool::new(1, 1);

    pool.add(Particle::born(Vec3::ZERO, Vec3::X));
    GravityAction {
      direction: Vec3::new(0.0, -10.0, 0.0),
    }
    .execute(&mut pool, &ParticleActionStep::new(0.5, &profile));

    assert_eq!(pool.get_particles()[0].velocity, Vec3::new(1.0, -5.0, 0.0));
  }
}
