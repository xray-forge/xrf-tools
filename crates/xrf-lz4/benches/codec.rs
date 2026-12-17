//! What LZ4 costs to compress and decompress an archive's entries: a config's text, which shrinks to a fraction, and a
//! texture's blocks, which repeat a few bytes at a time and are most of what a level reads.

use std::hint::black_box;

use xrf_bench::{Criterion, SyntheticConfig, Throughput, bench_main};
use xrf_lz4::{Lz4Decoder, Lz4Encoder};

/// Sections of the config, which bring it to about 250 KB, a large one of the game's.
const SECTION_COUNT: usize = 512;

/// Blocks along each side of the texture, so 256 KB of them, half its 1,024 texels' worth.
const TEXTURE_SIDE: u32 = 181;

/// Colour blocks of eight bytes over a smooth picture: two end colours that change slowly, then a pattern of texels
/// that comes back often on flat stretches and seldom on rough ones.
fn texture() -> Vec<u8> {
  let mut state: u32 = 0x9e37_79b9;

  (0..TEXTURE_SIDE * TEXTURE_SIDE)
    .flat_map(|index| {
      let (column, row): (u32, u32) = (index % TEXTURE_SIDE, index / TEXTURE_SIDE);
      let light: u16 = ((column / 6 + row / 9) % 32) as u16;

      state ^= state << 13;
      state ^= state >> 17;
      state ^= state << 5;

      let texels: u32 = if (column / 12 + row / 12).is_multiple_of(2) {
        0x5555_aaaa ^ (state % 5)
      } else {
        state
      };
      let mut block: [u8; 8] = [0; 8];

      block[..2].copy_from_slice(&((light << 11) | (light << 6) | light).to_le_bytes());
      block[2..4].copy_from_slice(&(((light / 2) << 11) | (light << 5)).to_le_bytes());
      block[4..].copy_from_slice(&texels.to_le_bytes());

      block
    })
    .collect()
}

fn bench_codec(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("codec");

  group.sample_size(20);

  for (name, source) in [
    ("config", SyntheticConfig::render(SECTION_COUNT).into_bytes()),
    ("texture", texture()),
  ] {
    let mut encoder: Lz4Encoder = Lz4Encoder::new();
    let block: Vec<u8> = encoder.compress(&source);
    let mut target: Vec<u8> = vec![0; source.len()];

    assert!(block.len() < source.len() * 3 / 4, "{name} shrinks");

    group.throughput(Throughput::Bytes(source.len() as u64));
    group.bench_function(format!("decompress/{name}"), |bencher| {
      bencher.iter(|| Lz4Decoder::decompress_into(black_box(&block), black_box(&mut target)).expect("decompresses"));
    });
    group.bench_function(format!("compress/{name}"), |bencher| {
      bencher.iter(|| black_box(encoder.compress(black_box(&source))));
    });
  }

  group.finish();
}

bench_main!(bench_codec);
