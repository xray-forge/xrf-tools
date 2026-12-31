//! Cost of reading, rewriting, decoding and seeking a sound.

use std::hint::black_box;
use std::sync::Arc;

use xrf_bench::{BatchSize, Criterion, Throughput, bench_main};
use xrf_sound::fixtures::VorbisNoiseFixture;
use xrf_sound::{LosslessDecoder, VorbisDecoder, VorbisFile};

/// Audio packets of the bench sound, about ten seconds of 48 kHz stereo.
const PACKETS: usize = 600;

/// Channels of the bench sounds.
const CHANNELS: u16 = 2;

/// Frames of the bench WAV source, ten seconds at the fixture's rate.
const WAVE_FRAMES: u32 = 10 * VorbisNoiseFixture::SAMPLE_RATE;

/// Returns a 16-bit PCM WAV of `WAVE_FRAMES` stereo frames of a ramp.
fn wave() -> Arc<[u8]> {
  let data_size: u32 = WAVE_FRAMES * u32::from(CHANNELS) * 2;
  let mut bytes: Vec<u8> = Vec::with_capacity(44 + data_size as usize);

  bytes.extend_from_slice(b"RIFF");
  bytes.extend_from_slice(&(36 + data_size).to_le_bytes());
  bytes.extend_from_slice(b"WAVEfmt ");
  bytes.extend_from_slice(&16u32.to_le_bytes());
  bytes.extend_from_slice(&1u16.to_le_bytes());
  bytes.extend_from_slice(&CHANNELS.to_le_bytes());
  bytes.extend_from_slice(&VorbisNoiseFixture::SAMPLE_RATE.to_le_bytes());
  bytes.extend_from_slice(&(VorbisNoiseFixture::SAMPLE_RATE * u32::from(CHANNELS) * 2).to_le_bytes());
  bytes.extend_from_slice(&(CHANNELS * 2).to_le_bytes());
  bytes.extend_from_slice(&16u16.to_le_bytes());
  bytes.extend_from_slice(b"data");
  bytes.extend_from_slice(&data_size.to_le_bytes());

  for frame in 0..WAVE_FRAMES {
    for channel in 0..CHANNELS {
      bytes.extend_from_slice(&((frame * 7 + u32::from(channel) * 1000) as u16).to_le_bytes());
    }
  }

  bytes.into()
}

/// Decodes every packet left in `decoder` and returns the number of samples.
fn decode_all<B: AsRef<[u8]>>(decoder: &mut VorbisDecoder<B>, samples: &mut Vec<f32>) -> usize {
  let mut decoded: usize = 0;

  while decoder.decode_next(samples).expect("decodes").is_some() {
    decoded += samples.len();
  }

  decoded
}

fn bench_file(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("file");
  let sound: Vec<u8> = VorbisNoiseFixture::sound(CHANNELS, PACKETS);

  VorbisFile::read_strictly_from_bytes(&sound).expect("reads");

  group.sample_size(20);

  // The header read touches only the first pages and the last one, whatever the sound's length.
  group.throughput(Throughput::Elements(1));
  group.bench_function("read_from_bytes", |bencher| {
    bencher.iter(|| black_box(VorbisFile::read_from_bytes(black_box(&sound)).expect("reads")));
  });

  group.throughput(Throughput::Bytes(sound.len() as u64));
  group.bench_function("read_strictly_from_bytes", |bencher| {
    bencher.iter(|| black_box(VorbisFile::read_strictly_from_bytes(black_box(&sound)).expect("reads")));
  });
  group.bench_function("rewrite_comments", |bencher| {
    bencher.iter(|| {
      black_box(
        VorbisFile::rewrite_comments(black_box(&sound), |comments| comments.insert(0, vec![0; 24])).expect("writes"),
      )
    });
  });

  group.finish();
}

fn bench_decoder(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("decoder");
  let sound: Arc<[u8]> = VorbisNoiseFixture::sound(CHANNELS, PACKETS).into();
  let middle: u64 = VorbisDecoder::open(Arc::clone(&sound))
    .expect("opens")
    .get_samples_count()
    / 2;
  let wave: Arc<[u8]> = wave();
  let mut samples: Vec<f32> = Vec::new();

  group.sample_size(20);
  group.throughput(Throughput::Bytes(sound.len() as u64));
  group.bench_function("decode/vorbis", |bencher| {
    bencher.iter(|| {
      let mut decoder: VorbisDecoder<Arc<[u8]>> = VorbisDecoder::open(Arc::clone(&sound)).expect("opens");

      black_box(decode_all(&mut decoder, &mut samples))
    });
  });

  group.throughput(Throughput::Elements(1));
  group.bench_function("seek/vorbis", |bencher| {
    bencher.iter_batched(
      || VorbisDecoder::open(Arc::clone(&sound)).expect("opens"),
      |mut decoder| {
        decoder.seek(black_box(middle)).expect("seeks");
        black_box(decoder.decode_next(&mut samples).expect("decodes"));
        decoder
      },
      BatchSize::SmallInput,
    );
  });

  group.throughput(Throughput::Bytes(wave.len() as u64));
  group.bench_function("decode/wave", |bencher| {
    bencher.iter(|| {
      let mut decoder: LosslessDecoder = LosslessDecoder::open(Arc::clone(&wave)).expect("opens");
      let mut decoded: usize = 0;

      while decoder.decode_next(&mut samples).expect("decodes").is_some() {
        decoded += samples.len();
      }

      black_box(decoded)
    });
  });

  group.finish();
}

bench_main!(bench_file, bench_decoder);
