use xrf_math::glam::{Mat4, Vec3};
use xrf_particles::{ParticleObject, ParticleUpdateContext};

use crate::level::particles::particle_stop::ParticleStop;
use crate::level::particles::placed_effect::PlacedEffect;

/// Effects playing at an emitter, one a [`PlacedEffect`]. One that ended keeps its slot until it is stopped.
#[derive(Default)]
pub(crate) struct EmitterEffects([Option<ParticleObject>; PlacedEffect::COUNT]);

impl EmitterEffects {
  /// Plays an effect at the emitter unless its slot is taken, as a zone creates its idle object once. Does nothing for
  /// an effect the library lacks.
  pub(crate) fn play(
    &mut self,
    effect: PlacedEffect,
    name: &str,
    transform: &Mat4,
    seed: i32,
    context: &ParticleUpdateContext<'_>,
    now: u64,
  ) {
    let slot: &mut Option<ParticleObject> = &mut self.0[effect.get_index()];

    if slot.is_some() {
      return;
    }

    // Each effect gets its own random sequence, so a campfire's effects do not repeat one another.
    let Some(instance) = context
      .library
      .create(name, seed ^ ((effect.get_index() as u32).cast_signed() << 16))
    else {
      return;
    };
    let mut object: ParticleObject = ParticleObject::new(instance);

    object.update_parent(transform, Vec3::ZERO);
    object.play(now, context);
    *slot = Some(object);
  }

  /// Stops an effect as `stop` asks.
  pub(crate) fn stop(&mut self, effect: PlacedEffect, stop: ParticleStop) {
    let slot: &mut Option<ParticleObject> = &mut self.0[effect.get_index()];

    match slot {
      Some(object) if stop == ParticleStop::Deferred => {
        if !object.is_stopping() {
          object.stop(true);
        }
      }
      _ => *slot = None,
    }
  }

  /// Moves every effect's sources to the emitter's new place, with its velocity (`UpdateParent`).
  pub(crate) fn move_to(&mut self, transform: &Mat4, velocity: Vec3) {
    for object in self.iter_mut() {
      object.update_parent(transform, velocity);
    }
  }

  /// Gives one effect's sources a velocity, as `CZoneCampfire::shedule_Update` moves its idle particles by the wind.
  pub(crate) fn carry(&mut self, effect: PlacedEffect, transform: &Mat4, velocity: Vec3) {
    if let Some(object) = &mut self.0[effect.get_index()] {
      object.update_parent(transform, velocity);
    }
  }

  /// Returns whether an effect played here and its last particle died.
  pub(crate) fn is_finished(&self) -> bool {
    self.iter().any(|object| !object.is_playing())
  }

  pub(crate) fn iter(&self) -> impl Iterator<Item = &ParticleObject> {
    self.0.iter().flatten()
  }

  pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = &mut ParticleObject> {
    self.0.iter_mut().flatten()
  }
}
