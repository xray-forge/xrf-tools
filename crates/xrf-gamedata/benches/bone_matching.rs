//! Benchmarks the mesh check's bone comparison per mesh and motion pair, by linear scan and by hash set.
//!
//! `MeshAssetsVerifier` compares bones only when the two counts match, so the worst case is a full match, where every
//! bone is searched for. The names are generated with a shared prefix, so comparisons go past the first byte.

use std::hint::black_box;

use xrf_bench::{BenchmarkId, Criterion, bench_main};
use xrf_collections::HashSet;

/// Bone counts covering the range of real X-Ray skeletons.
const BONE_COUNTS: [usize; 4] = [32, 64, 128, 256];

/// Returns the bone names of a skeleton.
fn bone_names(count: usize) -> Vec<String> {
  (0..count).map(|index| format!("bip01_spine_bone_{index:03}")).collect()
}

/// Scans the motion's bones for each bone of the mesh, as the check does.
fn matches_by_scan(mesh: &[String], motion: &[&str]) -> bool {
  !mesh.iter().any(|name| !motion.contains(&name.as_str()))
}

/// Hashes the motion's bones once, then looks up each bone of the mesh.
fn matches_by_set(mesh: &[String], motion: &[&str]) -> bool {
  let motion: HashSet<&str> = motion.iter().copied().collect();

  !mesh.iter().any(|name| !motion.contains(name.as_str()))
}

fn bench_bone_matching(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("bone_matching");

  for count in BONE_COUNTS {
    let mesh: Vec<String> = bone_names(count);
    let motion: Vec<&str> = mesh.iter().map(String::as_str).collect();

    group.bench_with_input(BenchmarkId::new("linear_scan", count), &count, |bencher, _| {
      bencher.iter(|| black_box(matches_by_scan(black_box(&mesh), black_box(&motion))));
    });

    group.bench_with_input(BenchmarkId::new("hash_set", count), &count, |bencher, _| {
      bencher.iter(|| black_box(matches_by_set(black_box(&mesh), black_box(&motion))));
    });
  }

  group.finish();
}

bench_main!(bench_bone_matching);
