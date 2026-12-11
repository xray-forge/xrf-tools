use xrf_math::glam::{Mat4, Vec3};

use crate::data::actions::targeting::particle_action_target_velocity::ParticleActionTargetVelocity;
use crate::simulation::actions::particle_action_step::ParticleActionStep;
use crate::simulation::pool::particle_pool::ParticlePool;

/// `PATargetVelocity`: shifts each particle's velocity towards a target.
pub(crate) struct TargetVelocityAction {
  velocity_local: Vec3,
  velocity: Vec3,
  scale: f32,
}

impl TargetVelocityAction {
  pub(crate) fn transform(&mut self, matrix: &Mat4) {
    self.velocity = matrix.transform_vector3(self.velocity_local);
  }

  pub(crate) fn execute(&self, pool: &mut ParticlePool, step: &ParticleActionStep<'_>) {
    let share: f32 = self.scale * step.dt;

    for m in pool.get_particles_mut() {
      m.velocity += (self.velocity - m.velocity) * share;
    }
  }
}

impl From<&ParticleActionTargetVelocity> for TargetVelocityAction {
  fn from(action: &ParticleActionTargetVelocity) -> Self {
    let velocity: Vec3 = Vec3::from(&action.velocity);

    Self {
      velocity_local: velocity,
      velocity,
      scale: action.scale,
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::glam::Vec3;

  use super::TargetVelocityAction;
  use crate::simulation::actions::particle_action_step::ParticleActionStep;
  use crate::simulation::particle_engine_profile::ParticleEngineProfile;
  use crate::simulation::pool::particle::Particle;
  use crate::simulation::pool::particle_pool::ParticlePool;

  #[test]
  fn shifts_the_velocity_a_share_of_the_way() {
    let profile: ParticleEngineProfile = ParticleEngineProfile::default();
    let mut pool: ParticlePool = ParticlePool::new(1, 1);

    pool.add(Particle::born(Vec3::ZERO, Vec3::ZERO));
    TargetVelocityAction {
      velocity_local: Vec3::Y * 4.0,
      velocity: Vec3::Y * 4.0,
      scale: 1.0,
    }
    .execute(&mut pool, &ParticleActionStep::new(0.25, &profile));

    assert_eq!(pool.get_particles()[0].velocity, Vec3::Y);
  }
}
