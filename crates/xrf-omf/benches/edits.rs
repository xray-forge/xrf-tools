//! What editing a motion library costs, once per `omf` command: filtering, renaming and copying motions of a bank the
//! size of `stalker_animation.omf`, the largest shipped.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use xrf_collections::HashMap;
use xrf_omf::{OmfFile, OmfMotionsProcessor};
use xrf_skeleton::{SkeletonMotion, SkeletonMotionBank, SkeletonMotionDefinition, SkeletonMotionPayload, SkeletonPart};

/// Motions of `stalker_animation.omf`.
const MOTIONS: usize = 979;

/// Key bytes a payload holds, 45 bones over 80 frames as xrf-skeleton's bank bench stores them.
const KEYS: usize = 19_669;

fn motion(index: usize) -> SkeletonMotion {
  let name: String = format!("norm_torso_{index:03}_walk_fwd");

  SkeletonMotion {
    definition: SkeletonMotionDefinition {
      name: name.clone(),
      flags: 0,
      bone_or_part: (index % 4) as u16,
      motion: index as u16,
      speed: 1.0,
      power: 1.0,
      accrue: 2.0,
      falloff: 2.0,
      marks: Vec::new(),
    },
    payload: SkeletonMotionPayload {
      label: name,
      count: 80,
      keys: (0..KEYS).map(|byte| (byte * 31 + index) as u8).collect(),
    },
  }
}

fn file() -> OmfFile {
  OmfFile {
    bank: SkeletonMotionBank {
      version: SkeletonMotionBank::MAXIMUM_VERSION,
      parts: vec![SkeletonPart {
        name: String::from("default"),
        bones: vec![(String::from("bip01"), 0)],
      }],
      motions: (0..MOTIONS).map(motion).collect(),
    },
  }
}

fn bench_edits(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("edits");
  let source: OmfFile = file();
  let copy = || OmfFile {
    bank: source.bank.clone(),
  };
  // Every tenth motion renamed, as a weapon's rename maps its handful of motions.
  let renames: HashMap<String, String> = (0..MOTIONS)
    .step_by(10)
    .map(|index| {
      (
        format!("norm_torso_{index:03}_walk_fwd"),
        format!("norm_torso_{index:03}_walk_forward"),
      )
    })
    .collect();

  group.bench_function("retain_motions", |bencher| {
    bencher.iter_batched(
      copy,
      |mut file| {
        black_box(
          OmfMotionsProcessor::retain_motions(&mut file, |name| name.ends_with("5_walk_fwd")).expect("retains"),
        );
        file
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("rename_motions", |bencher| {
    bencher.iter_batched(
      copy,
      |mut file| {
        black_box(OmfMotionsProcessor::rename_motions(&mut file, black_box(&renames)).expect("renames"));
        file
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("duplicate_motion", |bencher| {
    bencher.iter_batched(
      copy,
      |mut file| {
        OmfMotionsProcessor::duplicate_motion(&mut file, "norm_torso_500_walk_fwd", "norm_torso_500_walk_once", true)
          .expect("duplicates");
        file
      },
      BatchSize::LargeInput,
    );
  });

  group.finish();
}

criterion_group! {
  name = benches;
  config = Criterion::default().sample_size(20);
  targets = bench_edits
}
criterion_main!(benches);
