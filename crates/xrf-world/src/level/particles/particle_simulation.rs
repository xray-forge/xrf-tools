use std::time::Duration;

use xrf_engine_target::XrayEngine;
use xrf_job::parallel::prelude::*;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_particles::{
  Particle, ParticleBounds, ParticleCollider, ParticleEffectInstance, ParticleEngineProfile, ParticleLibrary,
  ParticleObject, ParticleUpdateContext,
};
use xrf_renderer_contract::{
  CameraFrustum, RenderParticle, RenderParticleEffect, RenderParticleStats, RenderParticleStep, RenderParticles,
};
use xrf_renderer_core::{ProxyHandle, ProxyStore};
use xrf_visual::EngineSpace;

use crate::level::particles::emitter_effects::EmitterEffects;
use crate::level::particles::particle_emitter::ParticleEmitter;
use crate::level::particles::particle_stop::ParticleStop;
use crate::level::particles::placed_effect::PlacedEffect;

/// Simulation of a level's particles: the library they play from, and the emitters with everything playing at them.
///
/// It runs in engine space, on the engine's clock and schedule. What it gives the renderer is in renderer space.
pub(crate) struct ParticleSimulation {
  library: ParticleLibrary,
  profile: ParticleEngineProfile,
  collider: Option<Box<dyn ParticleCollider>>,
  emitters: ProxyStore<ParticleEmitter>,
}

impl ParticleSimulation {
  /// Fewest objects given to one worker; waking it for fewer costs more than it saves.
  const STEPPED_PER_WORKER: usize = 8;

  /// Creates a simulation without emitters. Without a `collider` no particle collides.
  pub(crate) fn new(
    library: ParticleLibrary,
    profile: ParticleEngineProfile,
    collider: Option<Box<dyn ParticleCollider>>,
  ) -> Self {
    Self {
      library,
      profile,
      collider,
      emitters: ProxyStore::new(),
    }
  }

  pub(crate) fn get_engine(&self) -> XrayEngine {
    self.profile.get_engine()
  }

  /// Returns whether an effect or group has this name.
  pub(crate) fn is_known(&self, name: &str) -> bool {
    self.library.get_effect(name).is_some() || self.library.get_group(name).is_some()
  }

  /// Adds an emitter at `transform` with nothing playing; `seed` starts the runs of its effects.
  ///
  /// A first-person emitter also stands at its true place, but its particles are drawn through the first-person lens.
  pub(crate) fn add_emitter(
    &mut self,
    transform: Mat4,
    seed: i32,
    is_first_person: bool,
  ) -> ProxyHandle<ParticleEmitter> {
    self.emitters.add(ParticleEmitter {
      transform,
      seed,
      is_first_person,
      effects: EmitterEffects::default(),
    })
  }

  /// Removes an emitter with everything playing at it.
  pub(crate) fn remove_emitter(&mut self, emitter: ProxyHandle<ParticleEmitter>) {
    self.emitters.remove(emitter);
  }

  /// Plays an effect or group at an emitter from engine time `now`, unless its slot is taken or the library lacks it.
  pub(crate) fn play(
    &mut self,
    emitter: ProxyHandle<ParticleEmitter>,
    effect: PlacedEffect,
    name: &str,
    now: Duration,
  ) {
    let Some(emitter) = self.emitters.get_mut(emitter) else {
      return;
    };

    emitter.effects.play(
      effect,
      name,
      &emitter.transform,
      emitter.seed,
      &ParticleUpdateContext {
        library: &self.library,
        profile: &self.profile,
        collider: self.collider.as_deref(),
      },
      Self::get_milliseconds(now),
    );
  }

  /// Stops an effect playing at an emitter, as `stop` asks.
  pub(crate) fn stop(&mut self, emitter: ProxyHandle<ParticleEmitter>, effect: PlacedEffect, stop: ParticleStop) {
    if let Some(emitter) = self.emitters.get_mut(emitter) {
      emitter.effects.stop(effect, stop);
    }
  }

  /// Moves an emitter and its effects, whose sources take on its velocity.
  pub(crate) fn move_emitter(&mut self, emitter: ProxyHandle<ParticleEmitter>, transform: Mat4, velocity: Vec3) {
    if let Some(emitter) = self.emitters.get_mut(emitter) {
      emitter.transform = transform;
      emitter.effects.move_to(&transform, velocity);
    }
  }

  /// Gives one effect's sources a velocity while the emitter stands still, as wind does with a campfire's flames.
  pub(crate) fn carry(&mut self, emitter: ProxyHandle<ParticleEmitter>, effect: PlacedEffect, velocity: Vec3) {
    if let Some(emitter) = self.emitters.get_mut(emitter) {
      emitter.effects.carry(effect, &emitter.transform, velocity);
    }
  }

  /// Returns whether an effect of the emitter ended by the last step.
  pub(crate) fn is_finished(&self, emitter: ProxyHandle<ParticleEmitter>) -> bool {
    self
      .emitters
      .get(emitter)
      .is_some_and(|emitter| emitter.effects.is_finished())
  }

  /// Moves every playing effect to the time of `step`, and adds those its views may see to `particles`.
  ///
  /// An effect that any of the views' frustums reaches is moved every frame, others as often as the engine's scheduler
  /// would by their distance from the eye. First-person effects move and show every frame, since no frustum here is the
  /// first-person lens's.
  pub(crate) fn simulate(
    &mut self,
    step: &RenderParticleStep<'_>,
    particles: &mut RenderParticles,
  ) -> RenderParticleStats {
    let mut stats: RenderParticleStats = RenderParticleStats {
      simulated: self.advance(step),
      ..RenderParticleStats::default()
    };

    for emitter in self.emitters.as_slice() {
      for effect in emitter
        .effects
        .iter()
        .flat_map(|object| object.get_instance().get_effects())
      {
        stats.effects += u32::from(effect.is_playing());
        stats.particles += effect.get_pool().len() as u32;

        Self::show(effect, emitter.is_first_person, step.frustums, particles);
      }
    }

    stats
  }

  /// Advances every object that is in view or due, and returns how many moved.
  fn advance(&mut self, step: &RenderParticleStep<'_>) -> u32 {
    let now: u64 = Self::get_milliseconds(step.time);
    let eye: Vec3 = EngineSpace::mirror(step.eye);
    let context: ParticleUpdateContext<'_> = ParticleUpdateContext {
      library: &self.library,
      profile: &self.profile,
      collider: self.collider.as_deref(),
    };
    // Most objects are neither in view nor due, so only the rest are split between workers.
    let mut due: Vec<(&mut ParticleObject, bool)> = self
      .emitters
      .as_mut_slice()
      .iter_mut()
      .flat_map(|emitter| {
        let is_first_person: bool = emitter.is_first_person;

        emitter.effects.iter_mut().map(move |object| (object, is_first_person))
      })
      .filter_map(|(object, is_first_person)| {
        let sphere: Vec4 = Self::get_sphere(object.get_instance().get_bounds());
        let is_in_view: bool = is_first_person || Self::is_seen(sphere, step.frustums);

        object.is_due(now, is_in_view).then_some((object, is_in_view))
      })
      .collect();
    let advance = |(object, is_in_view): &mut (&mut ParticleObject, bool)| -> u32 {
      u32::from(object.advance(now, eye, *is_in_view, &context))
    };

    if step.is_parallel {
      due
        .par_iter_mut()
        .with_min_len(Self::STEPPED_PER_WORKER)
        .map(advance)
        .sum()
    } else {
      due.iter_mut().map(advance).sum()
    }
  }

  /// Adds an effect to `particles` if it draws anything that one of `frustums` or the first-person lens may see.
  fn show(
    effect: &ParticleEffectInstance,
    is_first_person: bool,
    frustums: &[CameraFrustum],
    particles: &mut RenderParticles,
  ) {
    let sphere: Vec4 = Self::get_sphere(effect.get_bounds());
    let living: &[Particle] = effect.get_pool().get_particles();

    if living.is_empty()
      || effect.get_definition().sprite.is_none()
      || !(is_first_person || Self::is_seen(sphere, frustums))
    {
      return;
    }

    particles.effects.push(RenderParticleEffect {
      sprite: effect.get_index(),
      first: particles.particles.len() as u32,
      count: living.len() as u32,
      sphere,
      is_first_person,
    });
    particles.particles.extend(living.iter().map(|particle| RenderParticle {
      position: EngineSpace::mirror(particle.position),
      rotation: particle.rotation,
      size: particle.size.truncate(),
      velocity: EngineSpace::mirror(particle.velocity),
      color: particle.color,
      frame: particle.get_frame_index(),
    }));
  }

  /// Returns the sphere around engine-space bounds, in renderer space.
  fn get_sphere(bounds: ParticleBounds) -> Vec4 {
    let (center, radius) = bounds.get_sphere();

    EngineSpace::mirror(center).extend(radius)
  }

  fn is_seen(sphere: Vec4, frustums: &[CameraFrustum]) -> bool {
    frustums.iter().any(|frustum| frustum.reaches(sphere))
  }

  /// Returns a time on the engine's clock, which counts whole milliseconds.
  fn get_milliseconds(time: Duration) -> u64 {
    time.as_millis() as u64
  }
}
