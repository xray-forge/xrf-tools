//! What editing a bank's motions costs, once per `omf` command: filtering, renaming and copying motions of a bank the
//! size of `stalker_animation.omf`, the largest shipped.

use std::hint::black_box;

use xrf_bench::{BatchSize, Criterion, bench_main};
use xrf_collections::HashMap;
use xrf_skeleton::SkeletonMotionBank;
use xrf_skeleton::fixtures::SkeletonMotionFixture;

/// Motions of `stalker_animation.omf`.
const MOTIONS: usize = 979;

fn motion_name(index: usize) -> String {
  format!("norm_torso_{index:03}_walk_fwd")
}

fn bench_edits(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("edits");
  let source: SkeletonMotionBank = SkeletonMotionFixture::STALKER.render_bank((0..MOTIONS).map(motion_name));
  let copy = || source.clone();
  // Every tenth motion renamed, as a weapon's rename maps its handful of motions.
  let renames: HashMap<String, String> = (0..MOTIONS)
    .step_by(10)
    .map(|index| (motion_name(index), format!("norm_torso_{index:03}_walk_forward")))
    .collect();

  group.sample_size(20);
  group.bench_function("retain_motions", |bencher| {
    bencher.iter_batched(
      copy,
      |mut bank| {
        black_box(
          bank
            .retain_motions(|name| name.ends_with("5_walk_fwd"))
            .expect("retains"),
        );
        bank
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("rename_motions", |bencher| {
    bencher.iter_batched(
      copy,
      |mut bank| {
        black_box(bank.rename_motions(black_box(&renames)).expect("renames"));
        bank
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("duplicate_motion", |bencher| {
    bencher.iter_batched(
      copy,
      |mut bank| {
        bank
          .duplicate_motion("norm_torso_500_walk_fwd", "norm_torso_500_walk_once")
          .expect("duplicates");
        bank
      },
      BatchSize::LargeInput,
    );
  });

  group.finish();
}

bench_main!(bench_edits);
