//! What LZO costs to compress and decompress an archive's entries: a config's text, which a volume stores compressed,
//! and vertices as a mesh lays them out, which repeat less and further apart.

use std::hint::black_box;

use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_lzo::{LzoDecoder, LzoEncoder};

/// Sections of the config, which bring it to about 200 KB, a large one of the game's.
const SECTION_COUNT: u32 = 512;

/// Vertices of the mesh, 32 bytes each.
const VERTEX_COUNT: u32 = 16_384;

fn config() -> Vec<u8> {
  let mut text: String = String::new();

  for section in 0..SECTION_COUNT {
    text.push_str(&format!("[section_{section}]:base_{}\r\n", section % 8));

    for field in 0..16 {
      text.push_str(&format!("field_{field:02} = value_{}\r\n", section * field % 97));
    }
  }

  text.into_bytes()
}

/// A position on a wavy sheet, packed normals and a texture coordinate, as floats and words.
fn mesh() -> Vec<u8> {
  (0..VERTEX_COUNT)
    .flat_map(|index| {
      let (column, row): (f32, f32) = ((index % 128) as f32, (index / 128) as f32);
      let height: f32 = (column * 0.21).sin() + (row * 0.13).cos();
      let mut vertex: Vec<u8> = Vec::with_capacity(32);

      for value in [column * 0.5, height, row * 0.5] {
        vertex.extend(value.to_le_bytes());
      }

      for value in [0x80ff_7f80_u32 ^ (index % 7), 0xff00_80ff, 0x00ff_80ff] {
        vertex.extend(value.to_le_bytes());
      }

      for value in [column / 128.0, row / 128.0] {
        vertex.extend(value.to_le_bytes());
      }

      vertex
    })
    .collect()
}

fn bench_codec(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("codec");

  group.sample_size(20);

  for (name, source) in [("config", config()), ("mesh", mesh())] {
    let mut encoder: LzoEncoder = LzoEncoder::new();
    let stream: Vec<u8> = encoder.compress(&source);
    let mut target: Vec<u8> = vec![0; source.len()];

    group.throughput(Throughput::Bytes(source.len() as u64));
    group.bench_function(format!("decompress/{name}"), |bencher| {
      bencher.iter(|| LzoDecoder::decompress_into(black_box(&stream), black_box(&mut target)).expect("decompresses"));
    });
    group.bench_function(format!("compress/{name}"), |bencher| {
      bencher.iter(|| black_box(encoder.compress(black_box(&source))));
    });
  }

  group.finish();
}

bench_main!(bench_codec);
