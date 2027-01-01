use std::sync::Arc;

use xray_particles::{ParticleEffect, ParticleEffectCollision, ParticleEffectFlags};
use xrf_math::glam::Vec3;

use crate::instance::particle_effect_instance::ParticleEffectInstance;
use crate::particle_collider::ParticleCollider;
use crate::particle_engine_profile::ParticleEngineProfile;
use crate::particle_library::ParticleLibrary;
use crate::particle_update_context::ParticleUpdateContext;
use crate::pool::particle_contact::ParticleContact;
use crate::tests::fixtures::{context, effect, moving, source_at};

struct Floor;

impl ParticleCollider for Floor {
  fn pick(&self, origin: Vec3, direction: Vec3, range: f32, _: bool) -> Option<ParticleContact> {
    if origin.y <= 0.0 || direction.y >= 0.0 {
      return None;
    }

    let distance: f32 = origin.y / -direction.y;

    (distance <= range).then_some(ParticleContact {
      distance,
      normal: Vec3::Y,
    })
  }
}

fn falling(flags: u32) -> ParticleEffectInstance {
  let mut definition: ParticleEffect = effect(
    "sparks",
    1,
    vec![source_at(1_000.0, [0.0, 0.01, 0.0], [1.0, -1.0, 0.0]), moving()],
  );

  definition.flags |= flags;
  definition.collision = Some(ParticleEffectCollision {
    collide_one_minus_friction: 0.5,
    collide_resilience: 0.5,
    collide_sqr_cutoff: 0.0,
  });

  let mut instance: ParticleEffectInstance = ParticleEffectInstance::new(Arc::new(definition), 0, 1);

  instance.play();
  instance
}

#[test]
fn reflects_a_particle_off_the_surface_it_crossed() {
  let profile: ParticleEngineProfile = ParticleEngineProfile::default();
  let library: ParticleLibrary = ParticleLibrary::default();
  let mut instance: ParticleEffectInstance = falling(ParticleEffectFlags::COLLISION);

  instance.update(
    33,
    &ParticleUpdateContext {
      library: &library,
      profile: &profile,
      collider: Some(&Floor),
    },
  );

  // Tangent (1, 0, 0) halved by friction, normal (0, -1, 0) reversed at half, moved from the start position.
  let particle = instance.get_pool().get_particles()[0];

  assert_eq!(particle.velocity, Vec3::new(0.5, 0.5, 0.0));
  assert_eq!(
    particle.position,
    Vec3::new(0.0, 0.01, 0.0) + Vec3::new(0.5, 0.5, 0.0) * 0.033
  );
}

#[test]
fn removes_a_particle_on_contact_when_the_effect_asks() {
  let profile: ParticleEngineProfile = ParticleEngineProfile::default();
  let library: ParticleLibrary = ParticleLibrary::default();
  let mut instance: ParticleEffectInstance =
    falling(ParticleEffectFlags::COLLISION | ParticleEffectFlags::COLLISION_DELETE);

  instance.update(
    33,
    &ParticleUpdateContext {
      library: &library,
      profile: &profile,
      collider: Some(&Floor),
    },
  );

  assert!(instance.get_pool().is_empty());
}

#[test]
fn passes_through_without_a_collider() {
  let profile: ParticleEngineProfile = ParticleEngineProfile::default();
  let library: ParticleLibrary = ParticleLibrary::default();
  let mut instance: ParticleEffectInstance = falling(ParticleEffectFlags::COLLISION);

  instance.update(33, &context(&library, &profile));

  assert!(instance.get_pool().get_particles()[0].position.y < 0.0);
}
