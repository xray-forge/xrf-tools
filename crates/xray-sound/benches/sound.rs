//! Cost of reading a sound's parameters and writing new ones, and of reading and writing the reverb preset library.

use std::hint::black_box;

use xray_chunk::ChunkWriter;
use xray_sound::{SoundEnvironment, SoundEnvironmentFile, SoundFile, XraySoundParameters};
use xrf_bench::{BatchSize, Criterion, Throughput, bench_main};
use xrf_sound::fixtures::VorbisNoiseFixture;

/// Audio packets of the bench sound, about ten seconds of 48 kHz stereo.
const PACKETS: usize = 600;

/// Presets of the bench library, about as many as in a shipped `senvironment.xr`.
const PRESETS: usize = 30;

/// Returns a library of `PRESETS` presets with the EAX defaults and distinct names.
fn library() -> Vec<u8> {
  let file: SoundEnvironmentFile = SoundEnvironmentFile {
    environments: (0..PRESETS)
      .map(|index| SoundEnvironment::new(&format!("environment_{index:02}")))
      .collect(),
  };
  let mut writer: ChunkWriter = ChunkWriter::new();

  file.write(&mut writer).expect("writes");
  writer.into_bytes()
}

fn bench_parameters(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("parameters");
  let parameters: XraySoundParameters = XraySoundParameters {
    max_distance: 150.0,
    ..XraySoundParameters::default()
  };
  let sound: Vec<u8> =
    SoundFile::write_parameters(&VorbisNoiseFixture::sound(2, PACKETS), &parameters).expect("writes");
  let head: &[u8] = &sound[..SoundFile::PARAMETERS_HEAD_SIZE];

  assert_eq!(SoundFile::read_parameters_from_head(head).expect("reads"), parameters);

  group.throughput(Throughput::Elements(1));
  group.bench_function("read_parameters_from_head", |bencher| {
    bencher.iter(|| black_box(SoundFile::read_parameters_from_head(black_box(head)).expect("reads")));
  });
  group.bench_function("write_parameters", |bencher| {
    bencher.iter(|| black_box(SoundFile::write_parameters(black_box(&sound), &parameters).expect("writes")));
  });
  group.finish();
}

fn bench_environment(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("environment");
  let bytes: Vec<u8> = library();
  let file: SoundEnvironmentFile = SoundEnvironmentFile::read_from_bytes(bytes.clone()).expect("reads");

  assert_eq!(file.environments.len(), PRESETS);

  group.sample_size(20);
  group.throughput(Throughput::Elements(PRESETS as u64));
  group.bench_function("read_from_bytes", |bencher| {
    bencher.iter_batched(
      || bytes.clone(),
      |bytes| black_box(SoundEnvironmentFile::read_from_bytes(bytes).expect("reads")),
      BatchSize::SmallInput,
    );
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| {
      let mut writer: ChunkWriter = ChunkWriter::new();

      black_box(&file).write(&mut writer).expect("writes");
      black_box(writer.into_bytes())
    });
  });

  group.finish();
}

bench_main!(bench_parameters, bench_environment);
