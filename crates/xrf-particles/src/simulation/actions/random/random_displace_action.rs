use xrf_math::glam::Mat4;

use crate::data::actions::random::particle_action_random_displace::ParticleActionRandomDisplace;
use crate::simulation::actions::particle_action_step::ParticleActionStep;
use crate::simulation::domain::particle_volume::ParticleVolume;
use crate::simulation::pool::particle_pool::ParticlePool;

/// `PARandomDisplace`: moves each particle by a random displacement from a volume, scaled to the step.
pub(crate) struct RandomDisplaceAction {
  displacement_local: ParticleVolume,
  displacement: ParticleVolume,
}

impl RandomDisplaceAction {
  pub(crate) fn transform(&mut self, matrix: &Mat4) {
    self
      .displacement
      .transform_direction_from(&self.displacement_local, matrix);
  }

  pub(crate) fn execute(&self, pool: &mut ParticlePool, step: &ParticleActionStep<'_>) {
    let (particles, random) = pool.split_mut();

    for m in particles {
      m.position += self.displacement.generate(random) * step.dt;
    }
  }
}

impl From<&ParticleActionRandomDisplace> for RandomDisplaceAction {
  fn from(action: &ParticleActionRandomDisplace) -> Self {
    let displacement: ParticleVolume = ParticleVolume::from(&action.gen_disp);

    Self {
      displacement_local: displacement.clone(),
      displacement,
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::glam::Vec3;

  use super::RandomDisplaceAction;
  use crate::simulation::actions::particle_action_step::ParticleActionStep;
  use crate::simulation::domain::particle_volume::ParticleVolume;
  use crate::simulation::domain::particle_volume_kind::ParticleVolumeKind;
  use crate::simulation::particle_engine_profile::ParticleEngineProfile;
  use crate::simulation::pool::particle::Particle;
  use crate::simulation::pool::particle_pool::ParticlePool;

  #[test]
  fn moves_by_a_point_volume_times_the_step() {
    let profile: ParticleEngineProfile = ParticleEngineProfile::default();
    let point: ParticleVolume = ParticleVolume {
      kind: ParticleVolumeKind::Point,
      p1: Vec3::new(0.0, 4.0, 0.0),
      p2: Vec3::ZERO,
      u: Vec3::ZERO,
      v: Vec3::ZERO,
      radius1: 0.0,
      radius2: 0.0,
      radius1_sqr: 0.0,
      radius2_sqr: 0.0,
    };
    let mut pool: ParticlePool = ParticlePool::new(1, 1);

    pool.add(Particle::born(Vec3::ZERO, Vec3::ZERO));
    RandomDisplaceAction {
      displacement_local: point.clone(),
      displacement: point,
    }
    .execute(&mut pool, &ParticleActionStep::new(0.25, &profile));

    assert_eq!(pool.get_particles()[0].position, Vec3::new(0.0, 1.0, 0.0));
  }
}
