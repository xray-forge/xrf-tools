//! What turning an editable object into a drawn model costs, over an object made here.
//!
//! The object is four surfaces of 64² hilly quads, 32,768 triangles, decompiled from level geometry as the scene editor
//! opens a level's visuals as objects. `compile` runs the Actor Editor's OGF export, reads the file back and packs it.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_editable_object::EditableObjectFile;
use xrf_level::LevelVertex;
use xrf_math::{Vector2d, Vector3d};
use xrf_object_visual::ObjectVisual;
use xrf_rawdata::{LevelVisualGeometry, ObjectCompileOptions, ObjectCompileSource, ObjectDecompiler, SurfaceDress};

/// Quads a side of each surface.
const SIDE: u32 = 64;

/// Surfaces of the object.
const SURFACES: u32 = 4;

fn height(x: f32, z: f32) -> f32 {
  (x * 0.2).sin() * (z * 0.15).cos()
}

/// One surface's quads as bare triangles, offset along x by its index so the four sit side by side.
fn surface(index: u32) -> LevelVisualGeometry {
  let offset: f32 = (index * SIDE) as f32;
  let corner = |x: u32, z: u32| {
    let (x, z): (f32, f32) = (offset + x as f32, z as f32);

    LevelVertex {
      position: Vector3d::new(x, height(x, z), z),
      normal: Vector3d::new(0.0, 1.0, 0.0),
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

fn bench_object_visual(criterion: &mut Criterion) {
  let surfaces: Vec<LevelVisualGeometry> = (0..SURFACES).map(surface).collect();
  let object: EditableObjectFile = ObjectDecompiler::decompile_level_geometry(&surfaces)
    .expect("the surfaces decompile")
    .object;
  let source: ObjectCompileSource = ObjectCompileSource {
    source_file: String::from("bench.object"),
    convertor: String::from("xrf-object-visual bench"),
    built_at: 0,
  };
  let options: ObjectCompileOptions = ObjectCompileOptions::default();
  let visual: ObjectVisual = ObjectVisual::compile(&object, &source, &options).expect("a visual");

  assert_eq!(
    visual.package.description.submeshes.len(),
    SURFACES as usize,
    "a submesh a surface"
  );

  let mut group = criterion.benchmark_group("object_visual");

  group.sample_size(20);
  group.throughput(Throughput::Elements(u64::from(SURFACES * SIDE * SIDE * 2)));
  group.bench_function("compile", |bencher| {
    bencher.iter(|| black_box(ObjectVisual::compile(black_box(&object), &source, &options).expect("a visual")));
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
  targets = bench_object_visual
}
criterion_main!(benches);
