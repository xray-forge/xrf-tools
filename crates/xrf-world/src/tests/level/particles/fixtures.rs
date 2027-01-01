use xray_particles::{
  ParticleAction, ParticleActionKillOld, ParticleActionMove, ParticleActionSource, ParticleActionType, ParticleDomain,
  ParticleDomainBasis, ParticleDomainPoints, ParticleEffect, ParticleEffectFlags, ParticleEffectSprite,
  ParticlesEffectsChunk, ParticlesFile, ParticlesGroupsChunk, ParticlesHeaderChunk,
};
use xrf_engine_target::XrayEngine;
use xrf_math::Vector3d;
use xrf_particles::{ParticleEngineProfile, ParticleLibrary};

use crate::level::particles::particle_simulation::ParticleSimulation;

// Place of the source of a `flame` about its emitter, in the simulation's space.
pub(crate) const SOURCE: [f32; 3] = [1.0, 2.0, 3.0];

fn point(place: [f32; 3]) -> ParticleDomain {
  let zero: Vector3d = Vector3d::new(0.0, 0.0, 0.0);

  ParticleDomain {
    domain_type: 0,
    coordinates: ParticleDomainPoints {
      p1: Vector3d::new(place[0], place[1], place[2]),
      p2: zero,
    },
    basis: ParticleDomainBasis { u: zero, v: zero },
    radius1: 0.0,
    radius2: 0.0,
    radius1_sqr: 0.0,
    radius2_sqr: 0.0,
  }
}

// An effect without particles, which plays until it is stopped.
pub(crate) fn still(name: &str) -> ParticleEffect {
  ParticleEffect {
    version: 1,
    name: String::from(name),
    max_particles: 1,
    actions: Vec::new(),
    flags: 1,
    frame: None,
    sprite: Some(ParticleEffectSprite {
      shader_name: String::from("particles\\add"),
      texture_name: String::from("pfx\\pfx_fog"),
    }),
    time_limit: None,
    collision: None,
    velocity_scale: None,
    description: None,
    rotation: None,
    editor_data: None,
  }
}

// An effect of one particle, which every step emits anew at its source, turned and moving as its emitter is.
pub(crate) fn flame(name: &str) -> ParticleEffect {
  ParticleEffect {
    actions: vec![
      ParticleAction::KillOld(Box::new(ParticleActionKillOld {
        action_flags: 0,
        action_type: ParticleActionType::KillOld,
        age_limit: 0.01,
        kill_less_than: 0,
      })),
      ParticleAction::Source(Box::new(ParticleActionSource {
        action_flags: ParticleAction::ALLOW_ROTATE,
        action_type: ParticleActionType::Source,
        position: point(SOURCE),
        velocity: point([0.0; 3]),
        rot: point([0.0; 3]),
        size: point([1.0; 3]),
        color: point([1.0; 3]),
        alpha: 1.0,
        particle_rate: 1_000.0,
        age: 0.0,
        age_sigma: 0.0,
        parent_vel: Vector3d::new(0.0, 0.0, 0.0),
        parent_motion: 1.0,
      })),
      ParticleAction::Move(Box::new(ParticleActionMove {
        action_flags: 0,
        action_type: ParticleActionType::Move,
      })),
    ],
    ..still(name)
  }
}

// A `flame` that goes out by itself within a second.
pub(crate) fn spark(name: &str) -> ParticleEffect {
  ParticleEffect {
    flags: ParticleEffectFlags::TIME_LIMIT | 1,
    time_limit: Some(0.05),
    ..flame(name)
  }
}

pub(crate) fn library(effects: Vec<ParticleEffect>) -> ParticleLibrary {
  ParticleLibrary::from(ParticlesFile {
    header: ParticlesHeaderChunk { version: 1 },
    effects: ParticlesEffectsChunk { effects },
    groups: ParticlesGroupsChunk { groups: Vec::new() },
  })
}

pub(crate) fn simulate(engine: XrayEngine, effects: Vec<ParticleEffect>) -> ParticleSimulation {
  ParticleSimulation::new(
    library(effects),
    ParticleEngineProfile::new(engine, ParticleEngineProfile::DEFAULT_UPDATE_COEFFICIENT),
    None,
  )
}
