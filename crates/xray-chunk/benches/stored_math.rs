//! Read and write cost of the stored types: single vectors, a record array, boxes, both matrix forms
//! and the packed AI node.

use std::hint::black_box;

use xray_chunk::{AiNodePosition, ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
use xrf_bench::{BenchCalls, Criterion, Throughput, bench_main};
use xrf_error::XrfResult;
use xrf_math::{Aabb, Affine3d, Matrix4x4, Vector3d};

/// Values per group, about a level's object count.
const COUNT: usize = 4_096;

/// Vectors in the record array: a large collision form's vertices.
const RECORD_COUNT: usize = 65_536;

/// Level's AI map box that the node positions pack against.
const NODE_BOUNDS: Aabb = Aabb {
  min: Vector3d::new(-500.0, -20.0, -500.0),
  max: Vector3d::new(500.0, 80.0, 500.0),
};
const PATCH_SIZE: f32 = 0.7;

fn vector(index: usize) -> Vector3d {
  let value: f32 = index as f32;

  Vector3d::new(value, value * 0.5, -value)
}

/// Returns the bytes of `values`, each written with `write_xr`.
fn written<T: ChunkReadWrite>(values: &[T]) -> Vec<u8> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  for value in values {
    writer.write_xr(value).expect("an in-memory write");
  }

  writer.buffer
}

/// Benches writing every value and reading every value back, separately.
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

fn bench_node_position(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("stored/ai_node_position");
  let points: Vec<Vector3d> = (0..COUNT).map(|index| &vector(index) * 0.1).collect();
  let packed: Vec<AiNodePosition> = points
    .iter()
    .map(|point| AiNodePosition::pack(point, PATCH_SIZE, &NODE_BOUNDS))
    .collect();

  group.throughput(Throughput::Elements(COUNT as u64));
  group.bench_function("pack", |bencher| {
    bencher.iter(|| BenchCalls::run_each(&points, |point| AiNodePosition::pack(point, PATCH_SIZE, &NODE_BOUNDS)));
  });
  group.bench_function("unpack", |bencher| {
    bencher.iter(|| BenchCalls::run_each(&packed, |position| position.unpack(PATCH_SIZE, &NODE_BOUNDS)));
  });
  group.finish();
}

bench_main!(bench_stored, bench_records, bench_node_position);
