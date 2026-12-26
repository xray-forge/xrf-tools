use xrf_math::glam::{Mat4, Vec3};

use crate::simulation::instance::particle_instance::ParticleInstance;
use crate::simulation::instance::particle_object::ParticleObject;
use crate::simulation::particle_engine_profile::ParticleEngineProfile;
use crate::simulation::particle_library::ParticleLibrary;
use crate::simulation::tests::fixtures::{context, effect, library, moving, source};

fn age_of(object: &ParticleObject) -> f32 {
  object
    .get_instance()
    .get_effects()
    .next()
    .map_or(0.0, |effect| effect.get_pool().get_particles()[0].age)
}

fn placed(library: &ParticleLibrary, profile: &ParticleEngineProfile, now: u64) -> ParticleObject {
  let instance: ParticleInstance = library.create("smoke", 1).expect("effect");
  let mut object: ParticleObject = ParticleObject::new(instance);

  object.update_parent(&Mat4::from_translation(Vec3::new(400.0, 0.0, 0.0)), Vec3::ZERO);
  object.play(now, &context(library, profile));
  object
}

#[test]
fn takes_a_step_as_it_plays_and_loops_without_a_limit() {
  let profile: ParticleEngineProfile = ParticleEngineProfile::default();
  let library: ParticleLibrary = library(vec![effect("smoke", 1, vec![source(1_000.0), moving()])], vec![]);
  let object: ParticleObject = placed(&library, &profile, 1_000);

  assert!(object.is_looped());
  assert_eq!(age_of(&object), 0.033);
}

#[test]
fn updates_a_far_hidden_object_only_when_the_scheduler_comes_round() {
  let profile: ParticleEngineProfile = ParticleEngineProfile::default();
  let library: ParticleLibrary = library(vec![effect("smoke", 1, vec![source(1_000.0), moving()])], vec![]);
  let mut object: ParticleObject = placed(&library, &profile, 1_000);

  // Due at once, then scheduled at the longest interval, 525 ms, for 400 m.
  object.advance(1_100, Vec3::ZERO, false, &context(&library, &profile));
  let after_schedule: f32 = age_of(&object);

  object.advance(1_400, Vec3::ZERO, false, &context(&library, &profile));
  assert_eq!(age_of(&object), after_schedule);

  // In view, it updates by all the time passed: 300 ms, clamped to three steps.
  object.advance(1_400, Vec3::ZERO, true, &context(&library, &profile));
  assert_eq!(age_of(&object), after_schedule + 0.033 + 0.033 + 0.033);
}

#[test]
fn is_due_in_view_or_when_the_scheduler_comes_round_as_it_advances() {
  let profile: ParticleEngineProfile = ParticleEngineProfile::default();
  let library: ParticleLibrary = library(vec![effect("smoke", 1, vec![source(1_000.0), moving()])], vec![]);
  let mut object: ParticleObject = placed(&library, &profile, 1_000);

  assert!(object.is_due(1_100, false));

  // Scheduled 525 ms later: hidden, it is not due until then; in view, it always is.
  object.advance(1_100, Vec3::ZERO, false, &context(&library, &profile));
  assert!(!object.is_due(1_400, false));
  assert!(!object.advance(1_400, Vec3::ZERO, false, &context(&library, &profile)));
  assert!(object.is_due(1_400, true));
  assert!(object.is_due(1_625, false));
}
