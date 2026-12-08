//! What LZHUF costs to compress and decompress the two payloads it codes: an archive volume's file descriptor table,
//! once per volume opened or packed, and an SDK thumbnail's preview, once per preview shown or saved.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_lzhuf::{LzhufDecoder, LzhufEncoder};

/// Files a volume holding `xrf-resources-extended` names, each one descriptor row.
const DESCRIPTOR_ROWS: u32 = 16_038;

/// Side of a preview, `THUMB_WIDTH` and `THUMB_HEIGHT`.
const PREVIEW_SIZE: u32 = 128;

/// A descriptor table as `xrf-pack` lays one out: per file the name's size, the real and compressed sizes, a CRC, the
/// name and an offset. Names run about the corpus's 45 bytes, over a few hundred directories.
fn descriptor_table() -> Vec<u8> {
  const FOLDERS: [&str; 6] = [
    "configs\\gameplay",
    "meshes\\dynamics",
    "textures\\act",
    "sounds\\characters_voice",
    "scripts\\xrf",
    "configs\\text\\eng",
  ];
  const STEMS: [&str; 5] = [
    "character_desc",
    "stalker_outfit",
    "weapon_hud",
    "dialog_manager",
    "anomaly_field",
  ];
  let mut table: Vec<u8> = Vec::new();
  let mut state: u32 = 0x9E37_79B1;

  for row in 0..DESCRIPTOR_ROWS {
    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);

    let name: String = format!(
      "{}\\{:02}\\{}_{row:05}.xml",
      FOLDERS[(row / 2_700) as usize],
      row / 64 % 48,
      STEMS[(state >> 29) as usize % STEMS.len()]
    );
    let size: u32 = state >> 18;

    table.extend_from_slice(&u16::try_from(name.len() + 4).expect("name fits").to_le_bytes());
    table.extend_from_slice(&size.to_le_bytes());
    table.extend_from_slice(&(size - size / 3).to_le_bytes());
    table.extend_from_slice(&state.rotate_left(7).to_le_bytes());
    table.extend_from_slice(name.as_bytes());
    table.extend_from_slice(&(row * 4_096).to_le_bytes());
  }

  table
}

/// A preview's `D3DCOLOR`s with the gradients and flat areas a rendered object has, as xrf-thm's bench draws one.
fn preview() -> Vec<u8> {
  (0..PREVIEW_SIZE * PREVIEW_SIZE)
    .flat_map(|index| {
      let (x, y): (u32, u32) = (index % PREVIEW_SIZE, index / PREVIEW_SIZE);

      if (x / 16 + y / 16) % 3 == 0 {
        [40, 40, 40, 255]
      } else {
        [(x * 2) as u8, (y * 2) as u8, ((x ^ y) & 0xff) as u8, 255]
      }
    })
    .collect()
}

fn bench_codec(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("codec");

  for (name, source) in [("preview", preview()), ("descriptor_table", descriptor_table())] {
    let blob: Vec<u8> = LzhufEncoder::compress(&source).expect("compresses");

    assert_eq!(LzhufDecoder::decompress(&blob).expect("decompresses"), source);

    group.throughput(Throughput::Bytes(source.len() as u64));
    group.bench_function(format!("decompress/{name}"), |bencher| {
      bencher.iter(|| black_box(LzhufDecoder::decompress(black_box(&blob)).expect("decompresses")));
    });
    group.bench_function(format!("compress/{name}"), |bencher| {
      bencher.iter(|| black_box(LzhufEncoder::compress(black_box(&source)).expect("compresses")));
    });
  }

  group.finish();
}

criterion_group! {
  name = benches;
  // A descriptor table codes in tens of milliseconds, so fewer samples keep the run short.
  config = Criterion::default().sample_size(20);
  targets = bench_codec
}
criterion_main!(benches);
