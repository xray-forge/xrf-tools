//! Costs of reading and writing a level's collision form, and of finding the points in it under open sky.

use std::hint::black_box;
use std::path::Path;

use xray_chunk::ChunkWriter;
use xray_level::fixtures::LevelCollisionFixture;
use xray_level::{LevelCformFile, LevelCformGeometry, LevelCformHeader};
use xrf_bench::{BatchSize, BenchCorpus, BenchmarkId, Criterion, Throughput, bench_main};
use xrf_math::Vector3d;

/// Grid sides to generate: a small level, and one near Zaton's 1.1 M vertices and 1.9 M faces.
const GRID_SIDES: [u32; 2] = [256, 1024];

/// Points tested along each side of the form's box.
const PLACES: u32 = 5;

/// Returns a grid of `side` × `side` vertices as the bytes of a `level.cform`.
fn grid_form(side: u32) -> Vec<u8> {
  let geometry: LevelCformGeometry = LevelCollisionFixture {
    cells: side - 1,
    cell_size: 1.0,
    origin: 0.0,
  }
  .render();
  let file: LevelCformFile = LevelCformFile {
    header: LevelCformHeader::of(&geometry).expect("a grid header"),
  };
  let mut writer: ChunkWriter = ChunkWriter::new();

  file
    .write_with_geometry(&geometry, &mut writer)
    .expect("a written grid");

  writer.buffer
}

/// Reads a form's header and geometry, and returns its face count so the read cannot be optimised away.
fn read_faces(bytes: Vec<u8>) -> usize {
  let (_, geometry): (LevelCformFile, LevelCformGeometry) =
    LevelCformFile::read_with_geometry_from_bytes(bytes).expect("a readable collision form");

  geometry.get_faces().len()
}

/// Returns points spread evenly over a form's box, at half its height.
fn list_places(header: &LevelCformHeader) -> Vec<Vector3d> {
  let size: Vector3d = header.bounds.get_size();
  let at = |step: u32| (step as f32 + 0.5) / PLACES as f32;

  (0..PLACES * PLACES)
    .map(|place| {
      let (x, z): (f32, f32) = (at(place % PLACES), at(place / PLACES));

      &header.bounds.min + &Vector3d::new(size.x * x, size.y * 0.5, size.z * z)
    })
    .collect()
}

fn bench_form(criterion: &mut Criterion, name: &str, bytes: &[u8]) {
  let (file, geometry): (LevelCformFile, LevelCformGeometry) =
    LevelCformFile::read_with_geometry_from_bytes(bytes.to_vec()).expect("a readable collision form");
  let mut written: ChunkWriter = ChunkWriter::new();

  file
    .write_with_geometry(&geometry, &mut written)
    .expect("a written collision form");
  assert_eq!(written.buffer, bytes, "{name} to come back byte for byte");

  let mut group = criterion.benchmark_group("cform");

  group.throughput(Throughput::Elements(u64::from(file.header.face_count)));
  // Cloned outside the measurement, since the read takes the bytes by value.
  group.bench_function(BenchmarkId::new("read", name), |bencher| {
    bencher.iter_batched(
      || bytes.to_vec(),
      |bytes| black_box(read_faces(black_box(bytes))),
      BatchSize::LargeInput,
    );
  });
  group.bench_function(BenchmarkId::new("write", name), |bencher| {
    bencher.iter(|| {
      let mut writer: ChunkWriter = ChunkWriter::new();

      file
        .write_with_geometry(black_box(&geometry), &mut writer)
        .expect("a written collision form");
      black_box(writer.buffer)
    });
  });

  let places: Vec<Vector3d> = list_places(&file.header);

  assert!(
    geometry.list_open_above(&places).contains(&true),
    "{name} to leave a place under the open sky, whose every face is looked at"
  );
  group.bench_function(BenchmarkId::new("open_above", name), |bencher| {
    bencher.iter(|| black_box(geometry.list_open_above(black_box(&places))));
  });
  group.finish();
}

fn bench_cform(criterion: &mut Criterion) {
  for side in GRID_SIDES {
    bench_form(criterion, &format!("grid_{side}"), &grid_form(side));
  }

  for form in BenchCorpus::read_files(|path| path.file_name().is_some_and(|name| name == LevelCformFile::FILE_NAME)) {
    let level: String = form
      .path
      .parent()
      .and_then(Path::file_name)
      .map_or_else(|| String::from("level"), |name| name.to_string_lossy().into_owned());

    bench_form(criterion, &level, &form.bytes);
  }
}

bench_main!(bench_cform);
