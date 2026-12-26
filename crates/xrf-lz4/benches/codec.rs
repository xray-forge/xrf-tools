//! Cost of compressing and decompressing archive blocks: a config's text and a texture. With `XRF_BENCH_CORPUS`, also a
//! sample of real textures, meshes and level geometry, whose runs and near repeats the synthetic inputs do not have.

use std::hint::black_box;
use std::path::Path;

use xrf_bench::{BenchCorpus, CorpusFile, Criterion, SyntheticConfig, Throughput, bench_main};
use xrf_lz4::{Lz4Decoder, Lz4Encoder};

/// Sections of the config, about 250 KB, as in a large game config.
const SECTION_COUNT: usize = 512;

/// Blocks along each side of the texture, 256 KB in total.
const TEXTURE_SIDE: u32 = 181;

/// Size of an archive block, which is compressed on its own.
const BLOCK_SIZE: usize = 256 * 1024;

/// Corpus blocks kept per kind, 8 MB of source.
const CORPUS_BLOCKS_MAX: usize = 32;

/// Sampling rate of the corpus: one file in this many of each kind is read, picked by its name.
const CORPUS_SAMPLING: u32 = 16;

/// Kinds of corpus file measured, by extension.
const CORPUS_KINDS: [&str; 3] = ["dds", "ogf", "geom"];

/// Corpus blocks of one kind.
struct CorpusBlocks {
  /// File extension.
  kind: &'static str,
  sources: Vec<Vec<u8>>,
}

/// Returns corpus blocks an archive would store compressed: a sample of each kind's files, cut into blocks that shrink.
fn corpus_blocks(encoder: &mut Lz4Encoder) -> Vec<CorpusBlocks> {
  let sampled = |path: &Path| {
    let name: &[u8] = path.file_name().map_or(&[], |name| name.as_encoded_bytes());
    // FNV-1a over the name, so the sample does not depend on the corpus's location.
    let hash: u32 = name.iter().fold(0x811c_9dc5_u32, |hash, &byte| {
      (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });

    // Every level names its one geometry file the same, so all of them are read.
    name == b"level.geom" || hash.is_multiple_of(CORPUS_SAMPLING)
  };

  let kind_of = |path: &Path| {
    CORPUS_KINDS
      .into_iter()
      .find(|kind| path.extension().is_some_and(|it| it == *kind))
  };
  let files: Vec<CorpusFile> = BenchCorpus::read_files(|path| kind_of(path).is_some() && sampled(path));

  CORPUS_KINDS
    .into_iter()
    .map(|kind| {
      let sources: Vec<Vec<u8>> = files
        .iter()
        .filter(|file| kind_of(&file.path) == Some(kind))
        .flat_map(|file| file.bytes.chunks(BLOCK_SIZE))
        .filter(|block| encoder.compress(block).len() < block.len())
        .take(CORPUS_BLOCKS_MAX)
        .map(<[u8]>::to_vec)
        .collect();

      CorpusBlocks { kind, sources }
    })
    .filter(|corpus| !corpus.sources.is_empty())
    .collect()
}

/// Returns eight-byte colour blocks of a smooth picture: two end colours that change slowly, then a texel pattern that
/// repeats often on flat stretches and rarely on rough ones.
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

  let mut encoder: Lz4Encoder = Lz4Encoder::new();

  for CorpusBlocks { kind, sources } in corpus_blocks(&mut encoder) {
    let blocks: Vec<Vec<u8>> = sources.iter().map(|source| encoder.compress(source)).collect();
    let mut target: Vec<u8> = vec![0; BLOCK_SIZE];
    let size: usize = sources.iter().map(Vec::len).sum();

    group.throughput(Throughput::Bytes(size as u64));
    group.bench_function(format!("decompress/corpus/{kind}"), |bencher| {
      bencher.iter(|| {
        for block in &blocks {
          black_box(Lz4Decoder::decompress_into(black_box(block), black_box(&mut target)).expect("decompresses"));
        }
      });
    });
    group.bench_function(format!("compress/corpus/{kind}"), |bencher| {
      bencher.iter(|| {
        for source in &sources {
          black_box(encoder.compress(black_box(source)));
        }
      });
    });
  }

  group.finish();
}

bench_main!(bench_codec);
