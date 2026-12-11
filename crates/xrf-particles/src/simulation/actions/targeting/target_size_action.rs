use xrf_math::glam::Vec3;

use crate::data::actions::targeting::particle_action_target_size::ParticleActionTargetSize;
use crate::simulation::actions::particle_action_step::ParticleActionStep;
use crate::simulation::pool::particle_pool::ParticlePool;

/// `PATargetSize`: shifts each particle's size towards a target, by a share per axis.
pub(crate) struct TargetSizeAction {
  size: Vec3,
  scale: Vec3,
}

impl TargetSizeAction {
  pub(crate) fn execute(&self, pool: &mut ParticlePool, step: &ParticleActionStep<'_>) {
    let share: Vec3 = self.scale * step.dt;

    for m in pool.get_particles_mut() {
      m.size += (self.size - m.size) * share;
    }
  }
}

impl From<&ParticleActionTargetSize> for TargetSizeAction {
  fn from(action: &ParticleActionTargetSize) -> Self {
    Self {
      size: Vec3::from(&action.size),
      scale: Vec3::from(&action.scale),
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::glam::Vec3;

  use super::TargetSizeAction;
  use crate::simulation::actions::particle_action_step::ParticleActionStep;
  use crate::simulation::particle_engine_profile::ParticleEngineProfile;
  use crate::simulation::pool::particle::Particle;
  use crate::simulation::pool::particle_pool::ParticlePool;

  #[test]
  fn grows_each_axis_by_its_own_share() {
    let profile: ParticleEngineProfile = ParticleEngineProfile::default();
    let mut pool: ParticlePool = ParticlePool::new(1, 1);

    pool.add(Particle::born(Vec3::ZERO, Vec3::ZERO));
    TargetSizeAction {
      size: Vec3::splat(3.0),
      scale: Vec3::new(1.0, 2.0, 0.0),
    }
    .execute(&mut pool, &ParticleActionStep::new(0.5, &profile));

    assert_eq!(pool.get_particles()[0].size, Vec3::new(2.0, 3.0, 1.0));
  }
}
