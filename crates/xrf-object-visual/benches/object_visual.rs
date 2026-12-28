//! Cost of compiling an editable object into a drawn model: OGF export, read back and packing.
//!
//! The object is four surfaces of 64² hilly quads, 32,768 triangles, decompiled from level geometry.

use std::hint::black_box;

use xray_editable_object::EditableObjectFile;
use xray_object_rawdata::fixtures::LevelHillFixture;
use xray_object_rawdata::{LevelVisualGeometry, ObjectCompileOptions, ObjectCompileSource, ObjectDecompiler};
use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_object_visual::ObjectVisual;

/// Surfaces the object is decompiled from.
const HILLS: LevelHillFixture = LevelHillFixture { surfaces: 4, side: 64 };

fn bench_object_visual(criterion: &mut Criterion) {
  let surfaces: Vec<LevelVisualGeometry> = HILLS.render();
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
    HILLS.surfaces as usize,
    "a submesh a surface"
  );

  let mut group = criterion.benchmark_group("object_visual");

  group.sample_size(20);
  group.throughput(Throughput::Elements(HILLS.get_triangles_count() as u64));
  group.bench_function("compile", |bencher| {
    bencher.iter(|| black_box(ObjectVisual::compile(black_box(&object), &source, &options).expect("a visual")));
  });
  group.finish();
}

bench_main!(bench_object_visual);
