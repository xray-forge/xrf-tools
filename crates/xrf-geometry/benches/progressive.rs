//! Benchmarks of making a level visual progressive, for a split at xrLC's largest, 2,048 faces, and one of 512. A level
//! compile does this once for each visual of 128 faces or more, and again for its fast path.

use std::hint::black_box;

use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_geometry::{ProgressiveMesh, ProgressivePoint};
use xrf_math::{Vector2d, Vector3d};

/// A rolling patch of quads, its edge open.
struct Patch {
  points: Vec<ProgressivePoint>,
  faces: Vec<[u16; 3]>,
}

/// Creates a patch of `cells` by `cells` quads.
fn patch(cells: usize) -> Patch {
  let side: usize = cells + 1;
  let points: Vec<ProgressivePoint> = (0..side * side)
    .map(|index| {
      let (x, z) = ((index / side) as f32, (index % side) as f32);

      ProgressivePoint {
        position: Vector3d::new(x, (x * 0.4).sin() * 0.6 + (z * 0.3).cos() * 0.4, z),
        coordinate: Vector2d::new(x / cells as f32, z / cells as f32),
      }
    })
    .collect();
  let mut faces: Vec<[u16; 3]> = Vec::with_capacity(cells * cells * 2);

  for x in 0..cells {
    for z in 0..cells {
      let at = |x: usize, z: usize| (x * side + z) as u16;
      let (a, b, c, d) = (at(x, z), at(x + 1, z), at(x + 1, z + 1), at(x, z + 1));

      faces.push([a, c, b]);
      faces.push([a, d, c]);
    }
  }

  Patch { points, faces }
}

fn bench_progressive(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("progressive/build");

  group.sample_size(20);

  for cells in [16, 32] {
    let Patch { points, faces } = patch(cells);
    let built: ProgressiveMesh = ProgressiveMesh::build(&points, &faces).expect("builds");

    assert!(built.windows.len() > 1, "the patch's interior collapses");

    group.throughput(Throughput::Elements(faces.len() as u64));
    group.bench_function(format!("{}_faces", faces.len()), |bencher| {
      bencher.iter(|| black_box(ProgressiveMesh::build(black_box(&points), black_box(&faces))));
    });
  }

  group.finish();
}

bench_main!(bench_progressive);
