//! Cost of decoding a motion, once per motion a viewer plays, a visual bakes or an object decompiles.

use std::hint::black_box;

use xray_skeleton::fixtures::SkeletonMotionFixture;
use xray_skeleton::{SkeletonBoneMotion, SkeletonMotionPayload};
use xrf_bench::{Criterion, Throughput, bench_main};

/// Shape of the decoded motion.
const MOTIONS: SkeletonMotionFixture = SkeletonMotionFixture::STALKER;

fn bench_motion(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("motion");
  let motion: SkeletonMotionPayload = MOTIONS.render_payload("motion");
  let bones: Vec<SkeletonBoneMotion> = motion.decode_bone_motions(MOTIONS.bones).expect("decodes");

  assert_eq!(bones.len(), MOTIONS.bones);
  assert_eq!(bones[0].rotations.len(), MOTIONS.frames as usize);
  assert_eq!(bones[19].translations.len(), MOTIONS.frames as usize);

  group.sample_size(20);
  group.throughput(Throughput::Bytes(motion.keys.len() as u64));
  group.bench_function("decode_bone_motions", |bencher| {
    bencher.iter(|| black_box(black_box(&motion).decode_bone_motions(MOTIONS.bones).expect("decodes")));
  });

  group.finish();
}

bench_main!(bench_motion);
