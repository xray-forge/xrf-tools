//! What stepping particle effects costs a frame, over effects made here.
//!
//! The busy effect is a source of 3,000 particles a second that live a second, so about 3,000 are alive at any time.
//! Each step moves them under gravity, a random acceleration, turbulence and damping, and fades their colour and
//! size, as a fire or smoke column does. The scene is 200 lighter emitters of 150 live particles each, as a level's
//! placed effects add up in view.
//!
//! Every effect runs to its steady state before it is measured, so a frame steps a full pool.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_engine_target::XrayEngine;
use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3};
use xrf_particles::{
  ParticleAction, ParticleActionDamping, ParticleActionGravity, ParticleActionKillOld, ParticleActionMove,
  ParticleActionRandomAcceleration, ParticleActionSource, ParticleActionTargetColor, ParticleActionTargetSize,
  ParticleActionTurbulence, ParticleActionType, ParticleDomain, ParticleDomainBasis, ParticleDomainPoints,
  ParticleEffect, ParticleEffectSprite, ParticleEngineProfile, ParticleLibrary, ParticleObject, ParticleUpdateContext,
  ParticlesEffectsChunk, ParticlesFile, ParticlesGroupsChunk, ParticlesHeaderChunk,
};

/// Milliseconds a frame lasts at 30 frames a second, about one engine step.
const FRAME: u64 = 33;

/// Emitters of the scene.
const SCENE: usize = 200;

const BUSY: &str = "benches\\busy";
const LIGHT: &str = "benches\\light";

/// A domain of `kind` (0 a point, 5 a sphere) at `p1`, with radii for a sphere.
fn domain(kind: u32, p1: [f32; 3], radius: f32) -> ParticleDomain {
  ParticleDomain {
    domain_type: kind,
    coordinates: ParticleDomainPoints {
      p1: Vector3d::new(p1[0], p1[1], p1[2]),
      p2: Vector3d::new(0.0, 0.0, 0.0),
    },
    basis: ParticleDomainBasis {
      u: Vector3d::new(0.0, 0.0, 0.0),
      v: Vector3d::new(0.0, 0.0, 0.0),
    },
    radius1: radius,
    radius2: 0.0,
    radius1_sqr: radius * radius,
    radius2_sqr: 0.0,
  }
}

/// The actions of a fire column emitting `rate` particles a second that live `age` seconds.
fn actions(rate: f32, age: f32) -> Vec<ParticleAction> {
  vec![
    ParticleAction::Source(Box::new(ParticleActionSource {
      action_flags: 0,
      action_type: ParticleActionType::Source,
      position: domain(5, [0.0, 0.0, 0.0], 0.5),
      velocity: domain(5, [0.0, 2.0, 0.0], 0.8),
      rot: domain(0, [0.0, 0.0, 0.0], 0.0),
      size: domain(0, [0.4, 0.4, 0.4], 0.0),
      color: domain(0, [1.0, 0.6, 0.2], 0.0),
      alpha: 1.0,
      particle_rate: rate,
      age: 0.0,
      age_sigma: 0.0,
      parent_vel: Vector3d::new(0.0, 0.0, 0.0),
      parent_motion: 0.0,
    })),
    ParticleAction::Gravity(Box::new(ParticleActionGravity {
      action_flags: 0,
      action_type: ParticleActionType::Gravity,
      direction: Vector3d::new(0.0, 0.5, 0.0),
    })),
    ParticleAction::RandomAccel(Box::new(ParticleActionRandomAcceleration {
      action_flags: 0,
      action_type: ParticleActionType::RandomAccel,
      gen_acc: domain(5, [0.0, 0.0, 0.0], 0.3),
    })),
    ParticleAction::Turbulence(Box::new(ParticleActionTurbulence {
      action_flags: 0,
      action_type: ParticleActionType::Turbulence,
      frequency: 0.8,
      octaves: 2,
      magnitude: 0.4,
      epsilon: 0.0001,
      offset: Vector3d::new(0.0, 0.0, 0.0),
    })),
    ParticleAction::Damping(Box::new(ParticleActionDamping {
      action_flags: 0,
      action_type: ParticleActionType::Damping,
      damping: Vector3d::new(0.95, 0.98, 0.95),
      v_low_sqr: 0.0,
      v_high_sqr: 1.0e10,
    })),
    ParticleAction::TargetColor(Box::new(ParticleActionTargetColor {
      action_flags: 0,
      action_type: ParticleActionType::TargetColor,
      color: Vector3d::new(0.2, 0.2, 0.2),
      alpha: 0.0,
      scale: 0.5,
      time_from: 0.0,
      time_to: 1.0,
    })),
    ParticleAction::TargetSize(Box::new(ParticleActionTargetSize {
      action_flags: 0,
      action_type: ParticleActionType::TargetSize,
      size: Vector3d::new(1.5, 1.5, 1.5),
      scale: Vector3d::new(0.5, 0.5, 0.5),
    })),
    ParticleAction::Move(Box::new(ParticleActionMove {
      action_flags: 0,
      action_type: ParticleActionType::Move,
    })),
    ParticleAction::KillOld(Box::new(ParticleActionKillOld {
      action_flags: 0,
      action_type: ParticleActionType::KillOld,
      age_limit: age,
      kill_less_than: 0,
    })),
  ]
}

/// A sprite effect of `actions`, holding up to `max_particles`.
fn effect(name: &str, max_particles: u32, actions: Vec<ParticleAction>) -> ParticleEffect {
  ParticleEffect {
    version: 1,
    name: String::from(name),
    max_particles,
    actions,
    flags: 1,
    frame: None,
    sprite: Some(ParticleEffectSprite {
      shader_name: String::from("particles\\add"),
      texture_name: String::from("pfx\\pfx_flame"),
    }),
    time_limit: None,
    collision: None,
    velocity_scale: None,
    description: None,
    rotation: None,
    editor_data: None,
  }
}

fn library() -> ParticleLibrary {
  ParticleLibrary::from(ParticlesFile {
    header: ParticlesHeaderChunk { version: 1 },
    effects: ParticlesEffectsChunk {
      effects: vec![
        effect(BUSY, 4_000, actions(3_000.0, 1.0)),
        effect(LIGHT, 300, actions(150.0, 1.0)),
      ],
    },
    groups: ParticlesGroupsChunk { groups: Vec::new() },
  })
}

/// A playing emitter of `name`, at `position`, run for two seconds so its pool is full.
fn emitter(
  name: &str,
  seed: i32,
  position: Vec3,
  now: &mut u64,
  context: &ParticleUpdateContext<'_>,
) -> ParticleObject {
  let mut object: ParticleObject = ParticleObject::new(context.library.create(name, seed).expect("a known effect"));

  object.update_parent(&Mat4::from_translation(position), Vec3::ZERO);
  object.play(*now, context);

  for _ in 0..60 {
    *now += FRAME;
    object.advance(*now, Vec3::ZERO, true, context);
  }

  object
}

/// Live particles across an emitter's effects.
fn live(object: &ParticleObject) -> usize {
  object
    .get_instance()
    .get_effects()
    .map(|effect| effect.get_pool().len())
    .sum()
}

fn bench_simulation(criterion: &mut Criterion) {
  let library: ParticleLibrary = library();
  let profile: ParticleEngineProfile =
    ParticleEngineProfile::new(XrayEngine::Vanilla, ParticleEngineProfile::DEFAULT_UPDATE_COEFFICIENT);
  let context: ParticleUpdateContext<'_> = ParticleUpdateContext {
    library: &library,
    profile: &profile,
    collider: None,
  };
  let mut now: u64 = 0;
  let mut busy: ParticleObject = emitter(BUSY, 1, Vec3::ZERO, &mut now, &context);
  let mut scene: Vec<ParticleObject> = (0..SCENE)
    .map(|index| {
      let position: Vec3 = Vec3::new((index % 20) as f32 * 8.0, 0.0, (index / 20) as f32 * 8.0);

      emitter(
        LIGHT,
        i32::try_from(index).expect("an emitter index") + 2,
        position,
        &mut now,
        &context,
      )
    })
    .collect();
  let busy_live: usize = live(&busy);
  let scene_live: usize = scene.iter().map(live).sum();

  assert!(
    busy_live > 2_000,
    "the busy effect to hold a full pool, not {busy_live}"
  );
  assert!(
    scene_live > SCENE * 100,
    "the scene to hold full pools, not {scene_live}"
  );

  let mut group = criterion.benchmark_group("simulation");

  group.throughput(Throughput::Elements(busy_live as u64));
  group.bench_function("frame/busy", |bencher| {
    bencher.iter(|| {
      now += FRAME;
      busy.advance(now, Vec3::ZERO, true, &context);
      black_box(live(&busy))
    });
  });
  group.throughput(Throughput::Elements(scene_live as u64));
  group.bench_function("frame/scene", |bencher| {
    bencher.iter(|| {
      now += FRAME;

      for object in &mut scene {
        object.advance(now, Vec3::ZERO, true, &context);
      }

      black_box(scene.iter().map(live).sum::<usize>())
    });
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_simulation
}
criterion_main!(benches);
