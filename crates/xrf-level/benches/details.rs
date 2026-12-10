//! What reading, writing and totalling a level's detail grid cost, over a grid made here.
//!
//! The grid is as large as the largest shipped one, 667,489 slots, each corner planting one of a small library's
//! objects or nothing, under hashed densities and light, so no slot repeats its neighbour.

use std::hint::black_box;

use xrf_bench::{BatchSize, Criterion, Throughput, bench_main};
use xrf_chunk::ChunkWriter;
use xrf_level::LevelDetailsFile;
use xrf_level::fixtures::LevelDetailsFixture;

/// 817² slots are 667,489, the largest shipped grid.
const DETAILS: LevelDetailsFixture = LevelDetailsFixture { side: 817 };

fn written(file: &LevelDetailsFile) -> Vec<u8> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  file.write(&mut writer).expect("written details");
  writer.buffer
}

fn bench_details(criterion: &mut Criterion) {
  let file: LevelDetailsFile = DETAILS.render();
  let bytes: Vec<u8> = written(&file);

  assert_eq!(
    LevelDetailsFile::read_from_bytes(bytes.clone()).expect("readable details"),
    file
  );

  let mut group = criterion.benchmark_group("details");

  group.throughput(Throughput::Elements(file.get_slots_count()));
  // The bytes are cloned outside the measurement, since the read takes them by value as a level open does.
  group.bench_function("read", |bencher| {
    bencher.iter_batched(
      || bytes.clone(),
      |bytes| {
        black_box(
          LevelDetailsFile::read_from_bytes(bytes)
            .expect("readable details")
            .slots
            .len(),
        )
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| black_box(written(black_box(&file)).len()));
  });
  group.bench_function("totals", |bencher| {
    bencher.iter(|| {
      let planted: u64 = black_box(&file).get_planted_slots_count();
      let usage: Vec<u64> = black_box(&file).get_object_usage();

      assert!(
        planted > 0 && usage.iter().all(|count| *count > 0),
        "the grid plants every object"
      );
      black_box((planted, usage))
    });
  });
  group.finish();
}

bench_main!(bench_details);
