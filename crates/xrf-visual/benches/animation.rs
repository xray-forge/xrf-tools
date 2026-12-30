//! Measures posing a synthetic skeleton for one frame.
//!
//! The skeleton is a stalker's 45 bones in a tree. Its motion of 80 frames mixes key runs as the shipped banks do:
//! streamed rotations over a held offset, both held, and streamed 8 and 16 bit translations. `xray-skeleton`'s motions
//! bench decodes the same keys.

use std::hint::black_box;
use std::sync::Arc;

use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_skeleton::fixtures::SkeletonMotionFixture;
use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_skeleton_xray_import::{XrayClipImport, XraySkeletonImport};
use xrf_visual::{AnimatedSkeleton, AnimationClip, AnimationLibrary};

const MOTION: &str = "norm_walk_fwd_0";

fn bench_animation(criterion: &mut Criterion) {
  let motions: SkeletonMotionFixture = SkeletonMotionFixture::STALKER;
  let bones: OgfSkeletonFixture = OgfSkeletonFixture { bones: motions.bones };
  let library: AnimationLibrary =
    AnimationLibrary::new(XrayClipImport::read_bank(motions.render_bank([String::from(MOTION)])));
  let skeleton: AnimatedSkeleton = AnimatedSkeleton::new(
    XraySkeletonImport::read(&bones.render_bones(), &bones.render_binds()).expect("binds pairing with bones"),
    vec![Arc::new(library)],
  );
  let clip: AnimationClip = skeleton.find_clip(MOTION).expect("a decodable motion");
  let pose: Vec<f32> = skeleton.pose_clip(&clip, 0.5);

  assert_eq!(pose.len() % motions.bones, 0, "a transform a bone");
  assert_ne!(pose, skeleton.pose_clip(&clip, 1.0), "the motion to move its bones");

  let mut group = criterion.benchmark_group("animation");
  let mut time: f32 = 0.0;

  group.throughput(Throughput::Elements(motions.bones as u64));
  group.bench_function("find_clip", |bencher| {
    bencher.iter(|| black_box(skeleton.find_clip(black_box(MOTION))));
  });
  group.bench_function("pose_clip", |bencher| {
    bencher.iter(|| {
      time = (time + 0.033) % 2.5;
      black_box(skeleton.pose_clip(black_box(&clip), time))
    });
  });
  group.finish();
}

bench_main!(bench_animation);
