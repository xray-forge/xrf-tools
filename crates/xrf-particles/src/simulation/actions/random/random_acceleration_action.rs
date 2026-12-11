use xrf_math::glam::Mat4;

use crate::data::actions::random::particle_action_random_acceleration::ParticleActionRandomAcceleration;
use crate::simulation::actions::particle_action_step::ParticleActionStep;
use crate::simulation::domain::particle_volume::ParticleVolume;
use crate::simulation::pool::particle_pool::ParticlePool;

/// `PARandomAccel`: adds a random acceleration from a volume to each particle every step.
pub(crate) struct RandomAccelerationAction {
  acceleration_local: ParticleVolume,
  acceleration: ParticleVolume,
}

impl RandomAccelerationAction {
  pub(crate) fn transform(&mut self, matrix: &Mat4) {
    self
      .acceleration
      .transform_direction_from(&self.acceleration_local, matrix);
  }

  pub(crate) fn execute(&self, pool: &mut ParticlePool, step: &ParticleActionStep<'_>) {
    let (particles, random) = pool.split_mut();

    for m in particles {
      m.velocity += self.acceleration.generate(random) * step.dt;
    }
  }
}

impl From<&ParticleActionRandomAcceleration> for RandomAccelerationAction {
  fn from(action: &ParticleActionRandomAcceleration) -> Self {
    let acceleration: ParticleVolume = ParticleVolume::from(&action.gen_acc);

    Self {
      acceleration_local: acceleration.clone(),
      acceleration,
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::glam::Vec3;

  use super::RandomAccelerationAction;
  use crate::simulation::actions::particle_action_step::ParticleActionStep;
  use crate::simulation::domain::particle_volume::ParticleVolume;
  use crate::simulation::domain::particle_volume_kind::ParticleVolumeKind;
  use crate::simulation::particle_engine_profile::ParticleEngineProfile;
  use crate::simulation::pool::particle::Particle;
  use crate::simulation::pool::particle_pool::ParticlePool;

  #[test]
  fn adds_a_drawn_acceleration_times_the_step() {
    let profile: ParticleEngineProfile = ParticleEngineProfile::default();
    let line: ParticleVolume = ParticleVolume {
      kind: ParticleVolumeKind::Line,
      p1: Vec3::ZERO,
      p2: Vec3::new(32_767.0, 0.0, 0.0),
      u: Vec3::ZERO,
      v: Vec3::ZERO,
      radius1: 0.0,
      radius2: 0.0,
      radius1_sqr: 0.0,
      radius2_sqr: 0.0,
    };
    let mut pool: ParticlePool = ParticlePool::new(1, 1);

    pool.add(Particle::born(Vec3::ZERO, Vec3::ZERO));
    RandomAccelerationAction {
      acceleration_local: line.clone(),
      acceleration: line,
    }
    .execute(&mut pool, &ParticleActionStep::new(0.5, &profile));

    // The first draw from seed one is 41 of 32767 along the line.
    assert_eq!(pool.get_particles()[0].velocity.x, 32_767.0 * (41.0 / 32_767.0) * 0.5);
  }
}
