//! Measures importing one sector of a synthetic level: an outdoor one the size of marsh's, a hierarchy of 10,000
//! drawable tiles of 16² quads in the vertex-lit declaration, 2.9 million vertices in all.

use std::hint::black_box;
use std::sync::Arc;

use xray_chunk::{ChunkWriter, InMemoryChunkDataSource};
use xray_level::fixtures::{LevelFloor, LevelFloorFixture};
use xray_level::{LevelGeomSource, LevelSectorComposition};
use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_material::Material;
use xrf_renderer_xray_import::XraySectorImport;

/// Tiles of the sector.
const FLOOR: LevelFloorFixture = LevelFloorFixture { tile: 16, tiles: 100 };

fn bench_sector(criterion: &mut Criterion) {
  let floor: LevelFloor = FLOOR.render();
  let mut writer: ChunkWriter = ChunkWriter::new();

  floor.buffers.write(&mut writer).expect("written geometry");

  let source: LevelGeomSource<InMemoryChunkDataSource> =
    LevelGeomSource::open_from_bytes(writer.buffer).expect("readable geometry");
  let composition: LevelSectorComposition = LevelSectorComposition::of(&floor.visuals, FLOOR.get_tiles_count());
  let materials: Arc<[Material]> = Arc::default();
  let import: XraySectorImport<'_, InMemoryChunkDataSource> =
    XraySectorImport::new(&floor.visuals, None, &source, &materials);

  assert_eq!(
    composition.drawables.len(),
    FLOOR.get_tiles_count() as usize,
    "the hierarchy reaches every tile"
  );
  assert!(import.import(0, &composition).skipped.is_empty(), "every tile packs");

  let mut group = criterion.benchmark_group("import");

  group.sample_size(10);
  group.throughput(Throughput::Elements(source.get_file().get_vertices_count()));
  group.bench_function("sector", |bencher| {
    bencher.iter(|| black_box(import.import(0, black_box(&composition)).sector.get_bytes()));
  });
  group.finish();
}

bench_main!(bench_sector);
