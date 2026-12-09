//! What reading, writing and totalling a level's detail grid cost, over a grid made here.
//!
//! The grid is as large as the largest shipped one, 667,489 slots, each corner planting one of a small library's
//! objects or nothing, under hashed heights and light, so no slot repeats its neighbour.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::ChunkWriter;
use xrf_level::{DetailModel, DetailVertex, LevelDetailsFile, LevelDetailsHeader, LevelDetailsSlot};
use xrf_math::Vector3d;

/// Slots a side of the grid: 817² is 667,489, the largest shipped grid.
const SIDE: u32 = 817;

/// Objects the library holds, as a level's grass and debris do.
const OBJECTS: u8 = 12;

/// One small object of the library: a quad of four vertices.
fn object(index: u8) -> DetailModel {
  let corner = |x: f32, z: f32| DetailVertex {
    position: Vector3d::new(x, f32::from(index) * 0.1, z),
    u: x,
    v: z,
  };

  DetailModel {
    shader: String::from("details\\blend"),
    texture: format!("detail\\detail_grass_{index}"),
    flags: 0,
    min_scale: 0.5,
    max_scale: 1.5,
    vertices: vec![corner(0.0, 0.0), corner(1.0, 0.0), corner(0.0, 1.0), corner(1.0, 1.0)],
    indices: vec![0, 1, 2, 2, 1, 3],
  }
}

/// The slot at `cell`: hashed words, then each corner set to an object or to nothing.
fn slot(cell: u32) -> [u32; LevelDetailsSlot::WORDS] {
  let hash = |salt: u32| (cell ^ salt).wrapping_mul(0x9E37_79B1) ^ cell.wrapping_mul(0x85EB_CA77);
  let words: [u32; LevelDetailsSlot::WORDS] = [hash(1), hash(2), hash(3), hash(4)];

  (0..LevelDetailsSlot::CORNERS).fold(words, |words, corner| {
    let pick: u32 = (hash(corner as u32 + 5) >> 24) % (u32::from(OBJECTS) + 4);
    let object: u8 = if pick < u32::from(OBJECTS) {
      pick as u8
    } else {
      LevelDetailsSlot::EMPTY_ID
    };

    LevelDetailsSlot::with_object(words, corner, object)
  })
}

fn details() -> LevelDetailsFile {
  LevelDetailsFile {
    header: LevelDetailsHeader {
      version: LevelDetailsFile::CURRENT_VERSION,
      object_count: u32::from(OBJECTS),
      offset_x: (SIDE / 2).cast_signed(),
      offset_z: (SIDE / 2).cast_signed(),
      size_x: SIDE,
      size_z: SIDE,
    },
    objects: (0..OBJECTS).map(object).collect(),
    slots: (0..SIDE * SIDE).map(slot).collect(),
  }
}

fn written(file: &LevelDetailsFile) -> Vec<u8> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  file.write(&mut writer).expect("written details");
  writer.buffer
}

fn bench_details(criterion: &mut Criterion) {
  let file: LevelDetailsFile = details();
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

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_details
}
criterion_main!(benches);
