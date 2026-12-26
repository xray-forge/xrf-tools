use xrf_math::glam::{Mat4, Vec3};

use crate::simulation::instance::particle_effect_instance::ParticleEffectInstance;
use crate::simulation::instance::particle_group_instance::ParticleGroupInstance;
use crate::simulation::particle_update_context::ParticleUpdateContext;
use crate::simulation::pool::particle_bounds::ParticleBounds;

/// `IParticleCustom`: a playing effect or group.
pub enum ParticleInstance {
  Effect(ParticleEffectInstance),
  Group(ParticleGroupInstance),
}

impl ParticleInstance {
  pub fn play(&mut self) {
    match self {
      Self::Effect(effect) => effect.play(),
      Self::Group(group) => group.play(),
    }
  }

  pub fn stop(&mut self, is_deferred: bool) {
    match self {
      Self::Effect(effect) => effect.stop(is_deferred),
      Self::Group(group) => group.stop(is_deferred),
    }
  }

  pub fn update_parent(&mut self, matrix: &Mat4, velocity: Vec3) {
    match self {
      Self::Effect(effect) => effect.update_parent(matrix, velocity),
      Self::Group(group) => group.update_parent(matrix, velocity),
    }
  }

  /// Steps the effect or group, `OnFrame`.
  pub fn update(&mut self, frame_milliseconds: u32, context: &ParticleUpdateContext<'_>) {
    match self {
      Self::Effect(effect) => effect.update(frame_milliseconds, context),
      Self::Group(group) => group.update(frame_milliseconds, context),
    }
  }

  pub fn is_playing(&self) -> bool {
    match self {
      Self::Effect(effect) => effect.is_playing(),
      Self::Group(group) => group.is_playing(),
    }
  }

  /// Returns the time limit in seconds, `GetTimeLimit`: -1 for an effect without one, as in the engine.
  pub fn get_time_limit(&self) -> f32 {
    match self {
      Self::Effect(effect) => effect.get_time_limit().unwrap_or(-1.0),
      Self::Group(group) => group.get_time_limit(),
    }
  }

  pub fn get_bounds(&self) -> ParticleBounds {
    match self {
      Self::Effect(effect) => effect.get_bounds(),
      Self::Group(group) => group.get_bounds(),
    }
  }

  /// Returns every effect drawn, which for a group includes each item's children.
  pub fn get_effects(&self) -> Box<dyn Iterator<Item = &ParticleEffectInstance> + '_> {
    match self {
      Self::Effect(effect) => Box::new(std::iter::once(effect)),
      Self::Group(group) => Box::new(group.get_effects()),
    }
  }
}
