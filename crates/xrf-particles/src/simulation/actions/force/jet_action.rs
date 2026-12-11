use xrf_math::glam::{Mat4, Vec3};

use crate::data::actions::force::particle_action_jet::ParticleActionJet;
use crate::simulation::actions::particle_action_step::ParticleActionStep;
use crate::simulation::domain::particle_volume::ParticleVolume;
use crate::simulation::pool::particle_pool::ParticlePool;

/// `PAJet`: accelerates particles near a centre by a random acceleration from a volume, falling off with distance.
pub(crate) struct JetAction {
  center_local: Vec3,
  acceleration_local: ParticleVolume,
  center: Vec3,
  acceleration: ParticleVolume,
  magnitude: f32,
  epsilon: f32,
  max_radius: f32,
}

impl JetAction {
  pub(crate) fn transform(&mut self, matrix: &Mat4) {
    self.center = matrix.transform_point3(self.center_local);
    self
      .acceleration
      .transform_direction_from(&self.acceleration_local, matrix);
  }

  pub(crate) fn execute(&self, pool: &mut ParticlePool, step: &ParticleActionStep<'_>) {
    let magdt: f32 = self.magnitude * step.dt;
    let max_radius_sqr: f32 = self.max_radius * self.max_radius;
    let is_limited: bool = max_radius_sqr < ParticleActionStep::MAX_FLOAT;
    let (particles, random) = pool.split_mut();

    for m in particles {
      let distance_sqr: f32 = (m.position - self.center).length_squared();

      if !is_limited || distance_sqr < max_radius_sqr {
        let acceleration: Vec3 = self.acceleration.generate(random);

        m.velocity += acceleration * (magdt / (distance_sqr + self.epsilon));
      }
    }
  }
}

impl From<&ParticleActionJet> for JetAction {
  fn from(action: &ParticleActionJet) -> Self {
    let center: Vec3 = Vec3::from(&action.center);
    let acceleration: ParticleVolume = ParticleVolume::from(&action.acc);

    Self {
      center_local: center,
      acceleration_local: acceleration.clone(),
      center,
      acceleration,
      magnitude: action.magnitude,
      epsilon: action.epsilon,
      max_radius: action.max_radius,
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::glam::Vec3;

  use super::JetAction;
  use crate::simulation::actions::particle_action_step::ParticleActionStep;
  use crate::simulation::domain::particle_volume::ParticleVolume;
  use crate::simulation::domain::particle_volume_kind::ParticleVolumeKind;
  use crate::simulation::particle_engine_profile::ParticleEngineProfile;
  use crate::simulation::pool::particle::Particle;
  use crate::simulation::pool::particle_pool::ParticlePool;

  #[test]
  fn accelerates_inside_the_radius_by_the_inverse_square_distance() {
    let profile: ParticleEngineProfile = ParticleEngineProfile::default();
    let point: ParticleVolume = ParticleVolume {
      kind: ParticleVolumeKind::Point,
      p1: Vec3::Y,
      p2: Vec3::ZERO,
      u: Vec3::ZERO,
      v: Vec3::ZERO,
      radius1: 0.0,
      radius2: 0.0,
      radius1_sqr: 0.0,
      radius2_sqr: 0.0,
    };
    let action: JetAction = JetAction {
      center_local: Vec3::ZERO,
      acceleration_local: point.clone(),
      center: Vec3::ZERO,
      acceleration: point,
      magnitude: 4.0,
      epsilon: 0.0,
      max_radius: 3.0,
    };
    let mut pool: ParticlePool = ParticlePool::new(2, 1);

    pool.add(Particle {
      previous_position: Vec3::ZERO,
      ..Particle::born(Vec3::new(2.0, 0.0, 0.0), Vec3::ZERO)
    });
    pool.add(Particle {
      previous_position: Vec3::ZERO,
      ..Particle::born(Vec3::new(5.0, 0.0, 0.0), Vec3::ZERO)
    });
    action.execute(&mut pool, &ParticleActionStep::new(1.0, &profile));

    assert_eq!(pool.get_particles()[0].velocity, Vec3::new(0.0, 1.0, 0.0));
    assert_eq!(pool.get_particles()[1].velocity, Vec3::ZERO);
  }
}
