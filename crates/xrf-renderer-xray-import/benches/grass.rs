//! Measures importing the grass of a synthetic level: a detail grid of 490,000 slots planting a dozen objects on a
//! collision floor of 245,000 faces, about Zaton's.

use std::hint::black_box;

use xray_level::fixtures::{LevelCollisionFixture, LevelDetailsFixture};
use xray_level::{LevelCformGeometry, LevelDetailsFile};
use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_renderer_xray_import::XrayGrassImport;

/// Detail grid of two-metre slots.
const DETAILS: LevelDetailsFixture = LevelDetailsFixture { side: 700 };

/// Collision floor under the whole detail grid, in four-metre cells.
const COLLISION: LevelCollisionFixture = LevelCollisionFixture {
  cells: DETAILS.side / 2,
  cell_size: 4.0,
  origin: -(DETAILS.side as f32),
};

fn bench_import(criterion: &mut Criterion) {
  let details: LevelDetailsFile = DETAILS.render();
  let collision: LevelCformGeometry = COLLISION.render();
  let is_passable = |_: u16| false;
  let importer: XrayGrassImport<'_> = XrayGrassImport::new(&details, &[], &collision, &is_passable);
  let planted: u64 = details.get_planted_slots_count();

  assert_eq!(
    importer.import().slots.len() as u64,
    planted,
    "every planted slot to find the floor"
  );

  let mut group = criterion.benchmark_group("import");

  group.sample_size(10);
  group.throughput(Throughput::Elements(planted));
  group.bench_function("grass", |bencher| {
    bencher.iter(|| black_box(importer.import().slots.len()));
  });
  group.finish();
}

bench_main!(bench_import);
