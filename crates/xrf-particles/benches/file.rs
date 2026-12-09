//! What reading, writing and indexing a particle library costs, over a library made here.
//!
//! The library has as many entries as a modded `particles.xr` of 1.3 MB: 1,600 effects of six actions each, and 400
//! groups of four effects each.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_math::Vector3d;
use xrf_particles::{
  ParticleAction, ParticleActionGravity, ParticleActionKillOld, ParticleActionMove, ParticleActionSource,
  ParticleActionTargetColor, ParticleActionTargetSize, ParticleActionType, ParticleDomain, ParticleDomainBasis,
  ParticleDomainPoints, ParticleEffect, ParticleEffectSprite, ParticleGroup, ParticleGroupEffect, ParticleLibrary,
  ParticlesEffectsChunk, ParticlesFile, ParticlesGroupsChunk, ParticlesHeaderChunk,
};

const EFFECTS: u32 = 1_600;
const GROUPS: u32 = 400;
const GROUP_EFFECTS: u32 = 4;

fn point(x: f32, y: f32, z: f32) -> ParticleDomain {
  ParticleDomain {
    domain_type: 0,
    coordinates: ParticleDomainPoints {
      p1: Vector3d::new(x, y, z),
      p2: Vector3d::new(0.0, 0.0, 0.0),
    },
    basis: ParticleDomainBasis {
      u: Vector3d::new(0.0, 0.0, 0.0),
      v: Vector3d::new(0.0, 0.0, 0.0),
    },
    radius1: 0.0,
    radius2: 0.0,
    radius1_sqr: 0.0,
    radius2_sqr: 0.0,
  }
}

fn effect(index: u32) -> ParticleEffect {
  let at: f32 = index as f32;

  ParticleEffect {
    version: 1,
    name: format!("benches\\effect_{index:04}"),
    max_particles: 100 + index % 400,
    actions: vec![
      ParticleAction::Source(Box::new(ParticleActionSource {
        action_flags: 0,
        action_type: ParticleActionType::Source,
        position: point(at, 0.0, 0.0),
        velocity: point(0.0, 1.0, 0.0),
        rot: point(0.0, 0.0, 0.0),
        size: point(1.0, 1.0, 1.0),
        color: point(1.0, 1.0, 1.0),
        alpha: 1.0,
        particle_rate: 50.0 + at,
        age: 0.0,
        age_sigma: 0.0,
        parent_vel: Vector3d::new(0.0, 0.0, 0.0),
        parent_motion: 0.0,
      })),
      ParticleAction::Gravity(Box::new(ParticleActionGravity {
        action_flags: 0,
        action_type: ParticleActionType::Gravity,
        direction: Vector3d::new(0.0, -9.8, 0.0),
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
        age_limit: 1.0 + at * 0.001,
        kill_less_than: 0,
      })),
    ],
    flags: 1,
    frame: None,
    sprite: Some(ParticleEffectSprite {
      shader_name: String::from("particles\\add"),
      texture_name: format!("pfx\\pfx_{}", index % 50),
    }),
    time_limit: None,
    collision: None,
    velocity_scale: None,
    description: None,
    rotation: None,
    editor_data: None,
  }
}

fn group(index: u32) -> ParticleGroup {
  ParticleGroup {
    version: 3,
    name: format!("benches\\group_{index:04}"),
    flags: 0,
    time_limit: 2.0,
    effects: (0..GROUP_EFFECTS)
      .map(|part| ParticleGroupEffect {
        name: format!("benches\\effect_{:04}", (index * GROUP_EFFECTS + part) % EFFECTS),
        on_play_child_name: String::new(),
        on_birth_child_name: String::new(),
        on_dead_child_name: String::new(),
        time_0: part as f32 * 0.1,
        time_1: 1.5,
        flags: 0,
      })
      .collect(),
    description: None,
    effects_old: None,
  }
}

fn library_file() -> ParticlesFile {
  ParticlesFile {
    header: ParticlesHeaderChunk { version: 1 },
    effects: ParticlesEffectsChunk {
      effects: (0..EFFECTS).map(effect).collect(),
    },
    groups: ParticlesGroupsChunk {
      groups: (0..GROUPS).map(group).collect(),
    },
  }
}

fn written(file: &ParticlesFile) -> Vec<u8> {
  let mut bytes: Vec<u8> = Vec::new();

  file.write_to(&mut bytes).expect("a written library");
  bytes
}

fn bench_file(criterion: &mut Criterion) {
  let file: ParticlesFile = library_file();
  let bytes: Vec<u8> = written(&file);

  assert_eq!(
    written(&ParticlesFile::read_from_bytes(bytes.clone()).expect("a readable library")),
    bytes,
    "the library to come back byte for byte"
  );

  let mut group = criterion.benchmark_group("file");

  group.throughput(Throughput::Elements(u64::from(EFFECTS + GROUPS)));
  // The bytes are cloned outside the measurement, since the read takes them by value as an open does.
  group.bench_function("read", |bencher| {
    bencher.iter_batched(
      || bytes.clone(),
      |bytes| {
        black_box(
          ParticlesFile::read_from_bytes(bytes)
            .expect("a readable library")
            .effects
            .effects
            .len(),
        )
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| black_box(written(black_box(&file)).len()));
  });
  // The file is built outside the measurement, since the library takes it by value as a read hands it over.
  group.bench_function("library", |bencher| {
    bencher.iter_batched(
      library_file,
      |file| {
        let library: ParticleLibrary = ParticleLibrary::from(file);

        assert_eq!(library.get_effect_count(), EFFECTS as usize, "every effect indexed");
        black_box(library)
      },
      BatchSize::LargeInput,
    );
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
  targets = bench_file
}
criterion_main!(benches);
