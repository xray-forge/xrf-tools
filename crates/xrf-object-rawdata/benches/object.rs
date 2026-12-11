//! What converting between level geometry, editable objects and OGFs costs, over geometry made here.
//!
//! Eight surfaces of 64² hilly quads, 65,536 triangles, as a level's visuals arrive at the decompiler: each a run of
//! bare triangles. The object they decompile into is compiled to a static OGF as the Actor Editor exports it, whole and
//! with the levels a progressive one is drawn from, and that OGF decompiled again and compared with itself, the round
//! trip a level's library objects take.

use std::hint::black_box;

use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_editable_object::EditableObjectFile;
use xrf_object_rawdata::fixtures::LevelHillFixture;
use xrf_object_rawdata::{
  LevelVisualGeometry, ObjectCompile, ObjectCompileSource, ObjectCompiler, ObjectDecompiler, ObjectVerification,
  ObjectVerifier,
};
use xrf_ogf::OgfFile;

/// The surfaces the object is decompiled from.
const HILLS: LevelHillFixture = LevelHillFixture { surfaces: 8, side: 64 };

fn bench_object(criterion: &mut Criterion) {
  let surfaces: Vec<LevelVisualGeometry> = HILLS.render();
  let object: EditableObjectFile = ObjectDecompiler::decompile_level_geometry(&surfaces)
    .expect("the surfaces decompile")
    .object;
  let source: ObjectCompileSource = ObjectCompileSource {
    source_file: String::from("bench.object"),
    convertor: String::from("xrf-object-rawdata bench"),
    built_at: 0,
  };
  let progressive: EditableObjectFile = EditableObjectFile {
    flags: object.flags | EditableObjectFile::PROGRESSIVE_FLAG,
    ..object.clone()
  };
  let compiled: ObjectCompile = ObjectCompiler::compile(&object, &source).expect("a compiled object");
  let compiled_bytes: usize = compiled.bytes.len();
  let ogf: OgfFile = OgfFile::read_from_bytes(compiled.bytes).expect("a readable OGF");
  let faces: usize = object
    .meshes
    .as_ref()
    .map_or(0, |meshes| meshes.iter().map(|mesh| mesh.faces.len()).sum());

  assert_eq!(faces, HILLS.get_triangles_count(), "every triangle kept");
  assert!(ObjectDecompiler::decompile(&ogf).is_ok(), "the OGF decompiles");
  assert!(
    ObjectCompiler::compile(&progressive, &source)
      .is_ok_and(|levelled| levelled.faces == faces && levelled.bytes.len() > compiled_bytes),
    "a progressive object stores coarser levels"
  );

  let compared: ObjectVerification = ObjectVerifier::compare(&ogf, &ogf);

  assert!(
    compared.is_equivalent() && compared.stats.faces_matched == faces,
    "an OGF is its own equal"
  );

  let mut group = criterion.benchmark_group("object");

  group.sample_size(20);
  group.throughput(Throughput::Elements(faces as u64));
  group.bench_function("decompile_level_geometry", |bencher| {
    bencher.iter(|| black_box(ObjectDecompiler::decompile_level_geometry(black_box(&surfaces)).expect("an object")));
  });
  group.bench_function("compile", |bencher| {
    bencher.iter(|| black_box(ObjectCompiler::compile(black_box(&object), &source).expect("an OGF")));
  });
  group.bench_function("compile_progressive", |bencher| {
    bencher.iter(|| black_box(ObjectCompiler::compile(black_box(&progressive), &source).expect("an OGF")));
  });
  group.bench_function("decompile", |bencher| {
    bencher.iter(|| black_box(ObjectDecompiler::decompile(black_box(&ogf)).expect("an object")));
  });
  group.bench_function("compare", |bencher| {
    bencher.iter(|| black_box(ObjectVerifier::compare(black_box(&ogf), &ogf)));
  });
  group.finish();
}

bench_main!(bench_object);
