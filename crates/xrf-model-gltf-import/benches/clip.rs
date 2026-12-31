//! Cost of reading the keys of a clip, which happens when it first plays.
//!
//! The clip turns and moves two bones over 30 seconds, with a key at every frame as an import from X-Ray writes them.

use std::hint::black_box;

use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_error::XrfError;
use xrf_gltf::json::animation::Property;
use xrf_gltf::{GltfContent, GltfFile, GltfFormat};
use xrf_model_definition::ClipSetSource;
use xrf_model_gltf_import::GltfClipImport;
use xrf_model_gltf_import::fixtures::{GltfClipFixture, GltfRiggedFixture, GltfTrackFixture};
use xrf_skeleton::ClipSet;

const FRAMES: usize = 900;
const RATE: f32 = 30.0;

fn create_track(node: usize, path: Property) -> GltfTrackFixture {
  GltfTrackFixture {
    node,
    path,
    times: (0..FRAMES).map(|frame| frame as f32 / RATE).collect(),
    values: (0..FRAMES)
      .map(|frame| {
        let (sine, cosine): (f32, f32) = (frame as f32 * 0.01).sin_cos();

        [sine, 0.0, 0.0, cosine]
      })
      .collect(),
    ..GltfTrackFixture::default()
  }
}

fn bench_clip(criterion: &mut Criterion) {
  let content: GltfContent = GltfRiggedFixture {
    clips: vec![GltfClipFixture {
      name: Some("walk"),
      tracks: [0, 1]
        .into_iter()
        .flat_map(|node| [Property::Rotation, Property::Translation].map(|path| create_track(node, path)))
        .collect(),
    }],
    ..GltfRiggedFixture::default()
  }
  .write(GltfFormat::Binary, "bench")
  .expect("a model that writes");
  let file: GltfFile =
    GltfFile::read(&content.bytes, |path| Err(XrfError::not_found(path))).expect("a file that reads");
  let set: ClipSet =
    GltfClipImport::read(file, &ClipSetSource::undescribed("bench.glb"), &[]).expect("clips that read");

  assert_eq!(set.tracks.read_tracks(0).expect("tracks")[1].rotations.len(), FRAMES);

  let mut group = criterion.benchmark_group("clip");

  group.throughput(Throughput::Elements(FRAMES as u64 * 4));
  group.bench_function("read_tracks", |bencher| {
    bencher.iter(|| black_box(set.tracks.read_tracks(black_box(0))));
  });
  group.finish();
}

bench_main!(bench_clip);
