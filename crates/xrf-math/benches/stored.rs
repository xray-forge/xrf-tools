//! What the stored types cost to read and write through a chunk: vectors one at a time and as a record array, boxes,
//! and both matrix forms.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
use xrf_error::XrfResult;
use xrf_math::{Aabb, Affine3d, Matrix4x4, Vector3d};

/// Values per group, about a level's object count.
const COUNT: usize = 4_096;

/// Vectors in the record array: a large collision form's vertices.
const RECORD_COUNT: usize = 65_536;

fn vector(index: usize) -> Vector3d {
  let value: f32 = index as f32;

  Vector3d::new(value, value * 0.5, -value)
}

/// `count` values, each written with `write_xr`.
fn written<T: ChunkReadWrite>(values: &[T]) -> Vec<u8> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  for value in values {
    writer.write_xr(value).expect("an in-memory write");
  }

  writer.buffer
}

/// Writes every value, then reads every one back, each benched apart.
fn bench_kind<T: ChunkReadWrite>(criterion: &mut Criterion, name: &str, values: &[T]) {
  let mut group = criterion.benchmark_group(format!("stored/{name}"));
  let bytes: Vec<u8> = written(values);

  group.throughput(Throughput::Elements(values.len() as u64));
  group.bench_function("read", |bencher| {
    bencher.iter(|| -> XrfResult {
      let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(black_box(&bytes))?;

      for _ in 0..values.len() {
        black_box(reader.read_xr::<T>()?);
      }

      Ok(())
    });
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| black_box(written(black_box(values))));
  });
  group.finish();
}

fn bench_stored(criterion: &mut Criterion) {
  let vectors: Vec<Vector3d> = (0..COUNT).map(vector).collect();
  let boxes: Vec<Aabb> = (0..COUNT)
    .map(|index| Aabb {
      min: vector(index),
      max: &vector(index) + &Vector3d::ONE,
    })
    .collect();
  let affines: Vec<Affine3d> = (0..COUNT)
    .map(|index| Affine3d::from_xyz(&vector(index)).with_translation(vector(index)))
    .collect();
  let matrices: Vec<Matrix4x4> = affines.iter().map(Matrix4x4::from).collect();

  bench_kind(criterion, "vector_3d", &vectors);
  bench_kind(criterion, "aabb", &boxes);
  bench_kind(criterion, "affine_3d", &affines);
  bench_kind(criterion, "matrix_4x4", &matrices);
}

fn bench_records(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("stored/vector_3d_records");
  let bytes: Vec<u8> = written(&(0..RECORD_COUNT).map(vector).collect::<Vec<Vector3d>>());

  group.throughput(Throughput::Elements(RECORD_COUNT as u64));
  group.bench_function("read", |bencher| {
    bencher.iter(|| -> XrfResult<Vec<Vector3d>> {
      let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(black_box(&bytes))?;

      reader.read_records::<Vector3d, 12>(RECORD_COUNT as u64, "vertices")
    });
  });
  group.finish();
}

criterion_group!(benches, bench_stored, bench_records);
criterion_main!(benches);
