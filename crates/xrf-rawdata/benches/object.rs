//! What converting between level geometry, editable objects and OGFs costs, over geometry made here.
//!
//! Eight surfaces of 64² hilly quads, 65,536 triangles, as a level's visuals arrive at the decompiler: each a run of
//! bare triangles. The object they decompile into is compiled to a static OGF as the Actor Editor exports it, and that
//! OGF decompiled again, the round trip a level's library objects take.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_editable_object::EditableObjectFile;
use xrf_level::LevelVertex;
use xrf_math::{Vector2d, Vector3d};
use xrf_ogf::OgfFile;
use xrf_rawdata::{
  LevelVisualGeometry, ObjectCompile, ObjectCompileSource, ObjectCompiler, ObjectDecompiler, SurfaceDress,
};

/// Quads a side of each surface.
const SIDE: u32 = 64;

/// Surfaces of the object.
const SURFACES: u32 = 8;

fn height(x: f32, z: f32) -> f32 {
  (x * 0.2).sin() * (z * 0.15).cos()
}

fn surface(index: u32) -> LevelVisualGeometry {
  let offset: f32 = (index * SIDE) as f32;
  let corner = |x: u32, z: u32| {
    let (x, z): (f32, f32) = (offset + x as f32, z as f32);
    let (dx, dz): (f32, f32) = (
      0.2 * (x * 0.2).cos() * (z * 0.15).cos(),
      -0.15 * (x * 0.2).sin() * (z * 0.15).sin(),
    );
    let normal: Vector3d = Vector3d::new(-dx, 1.0, -dz);

    LevelVertex {
      position: Vector3d::new(x, height(x, z), z),
      normal: &normal / normal.length(),
      tangent: None,
      binormal: None,
      texture_coordinate: Vector2d::new(x / 8.0, z / 8.0),
      lightmap_coordinate: None,
      color: None,
      hemi: 0,
    }
  };
  let vertices: Vec<LevelVertex> = (0..SIDE * SIDE)
    .flat_map(|quad| {
      let (x, z): (u32, u32) = (quad / SIDE, quad % SIDE);

      [
        corner(x, z),
        corner(x + 1, z + 1),
        corner(x + 1, z),
        corner(x, z),
        corner(x, z + 1),
        corner(x + 1, z + 1),
      ]
    })
    .collect();

  LevelVisualGeometry {
    texture: format!("terrain\\terrain_{index}"),
    shader: String::from("default"),
    dress: SurfaceDress {
      compiler_shader: String::from(SurfaceDress::DEFAULT_SETTING),
      game_material: String::from(SurfaceDress::DEFAULT_SETTING),
    },
    indices: (0..vertices.len() as u16).collect(),
    vertices,
  }
}

fn bench_object(criterion: &mut Criterion) {
  let surfaces: Vec<LevelVisualGeometry> = (0..SURFACES).map(surface).collect();
  let object: EditableObjectFile = ObjectDecompiler::decompile_level_geometry(&surfaces)
    .expect("the surfaces decompile")
    .object;
  let source: ObjectCompileSource = ObjectCompileSource {
    source_file: String::from("bench.object"),
    convertor: String::from("xrf-rawdata bench"),
    built_at: 0,
  };
  let compiled: ObjectCompile = ObjectCompiler::compile(&object, &source).expect("a compiled object");
  let ogf: OgfFile = OgfFile::read_from_bytes(compiled.bytes).expect("a readable OGF");
  let faces: usize = object
    .meshes
    .as_ref()
    .map_or(0, |meshes| meshes.iter().map(|mesh| mesh.faces.len()).sum());

  assert_eq!(faces, (SURFACES * SIDE * SIDE * 2) as usize, "every triangle kept");
  assert!(ObjectDecompiler::decompile(&ogf).is_ok(), "the OGF decompiles");

  let mut group = criterion.benchmark_group("object");

  group.sample_size(20);
  group.throughput(Throughput::Elements(faces as u64));
  group.bench_function("decompile_level_geometry", |bencher| {
    bencher.iter(|| black_box(ObjectDecompiler::decompile_level_geometry(black_box(&surfaces)).expect("an object")));
  });
  group.bench_function("compile", |bencher| {
    bencher.iter(|| black_box(ObjectCompiler::compile(black_box(&object), &source).expect("an OGF")));
  });
  group.bench_function("decompile", |bencher| {
    bencher.iter(|| black_box(ObjectDecompiler::decompile(black_box(&ogf)).expect("an object")));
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
  targets = bench_object
}
criterion_main!(benches);
