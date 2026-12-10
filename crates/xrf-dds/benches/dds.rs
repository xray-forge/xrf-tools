//! What reducing a mip chain, encoding, decoding and comparing a texture cost, over a picture made here.
//!
//! The picture is synthetic so the figures follow the crate rather than one texture: broad gradients under a byte of
//! hashed noise in every channel, alpha included, so the block encoders search as they do on authored pixels and no
//! block is flat. [`SIDE`] is a common size for a world texture; the figures scale with its area.
//!
//! Everything runs on rayon's pool, as the commands run it, so a figure is wall time over every worker.

use std::hint::black_box;

use ddsfile::{D3DFormat, Dds, NewD3dParams};
use xrf_bench::{BatchSize, BenchmarkId, Criterion, SyntheticPicture, bench_main};
use xrf_dds::{DdsEncoding, DdsFile, DdsMipChain, DdsMipFilter, DdsMipmaps, ImageFormat, Quality, Rgba, RgbaImage};

/// Texels a side of the picture.
const SIDE: u32 = 1024;

fn picture() -> RgbaImage {
  let picture: SyntheticPicture = SyntheticPicture { side: SIDE };

  RgbaImage::from_fn(SIDE, SIDE, |x, y| Rgba(picture.get_texel(x, y)))
}

/// The picture encoded base only in `format`, as a decode or a compare reads it.
fn encoded(format: ImageFormat) -> DdsFile {
  DdsEncoding::new(format, Quality::Fast)
    .encode(&DdsMipChain::build(picture(), DdsMipmaps::Disabled).expect("a chain builds"))
    .expect("the picture encodes")
}

/// The picture's alpha as an `A8` file, the layout `image_dds` refuses and the mask expansion decodes.
fn alpha_only() -> DdsFile {
  let mut dds: Dds = Dds::new_d3d(NewD3dParams {
    height: SIDE,
    width: SIDE,
    depth: None,
    format: D3DFormat::A8,
    mipmap_levels: None,
    caps2: None,
  })
  .expect("an A8 header builds");
  let mut bytes: Vec<u8> = Vec::new();

  dds.data = picture().pixels().map(|pixel| pixel[3]).collect();
  dds.write(&mut bytes).expect("an A8 file writes");

  DdsFile::read_from_vec(bytes).expect("an A8 file reads")
}

fn bench_mip_chain(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("dds/mip_chain");

  for filter in [DdsMipFilter::Box, DdsMipFilter::Kaiser] {
    group.bench_function(BenchmarkId::from_parameter(filter.label()), |bencher| {
      bencher.iter_batched(
        picture,
        |base| DdsMipChain::build(base, DdsMipmaps::Filtered(filter)).expect("a chain builds"),
        BatchSize::LargeInput,
      );
    });
  }

  group.finish();
}

fn bench_encode(criterion: &mut Criterion) {
  let base: DdsMipChain = DdsMipChain::build(picture(), DdsMipmaps::Disabled).expect("a chain builds");
  let chain: DdsMipChain =
    DdsMipChain::build(picture(), DdsMipmaps::Filtered(DdsMipFilter::Box)).expect("a chain builds");
  let mut group = criterion.benchmark_group("dds/encode");

  for (label, format, chain) in [
    ("bc1", ImageFormat::BC1RgbaUnorm, &base),
    ("bc3", ImageFormat::BC3RgbaUnorm, &base),
    ("bc3_chain", ImageFormat::BC3RgbaUnorm, &chain),
    ("rgba8", ImageFormat::Rgba8Unorm, &base),
  ] {
    let encoding: DdsEncoding = DdsEncoding::new(format, Quality::Fast);

    group.bench_function(label, |bencher| {
      bencher.iter(|| encoding.encode(black_box(chain)).expect("the chain encodes"));
    });
  }

  group.finish();
}

fn bench_decode(criterion: &mut Criterion) {
  let reference: RgbaImage = picture();
  let bc1: DdsFile = encoded(ImageFormat::BC1RgbaUnorm);
  let bc3: DdsFile = encoded(ImageFormat::BC3RgbaUnorm);
  let a8: DdsFile = alpha_only();
  let mut group = criterion.benchmark_group("dds/decode");

  group.bench_function("bc1", |bencher| {
    bencher.iter(|| black_box(&bc1).decode_rgba(0).expect("BC1 decodes"));
  });
  group.bench_function("bc3", |bencher| {
    bencher.iter(|| black_box(&bc3).decode_rgba(0).expect("BC3 decodes"));
  });
  group.bench_function("a8", |bencher| {
    bencher.iter(|| black_box(&a8).decode_rgba(0).expect("A8 decodes"));
  });
  group.bench_function("bc3_compare", |bencher| {
    bencher.iter(|| black_box(&bc3).compare_rgba(0, &reference).expect("BC3 compares"));
  });
  group.bench_function("bc3_sdk_alpha", |bencher| {
    bencher.iter(|| black_box(&bc3).decode_sdk_alpha().expect("DXT5 alpha decodes"));
  });

  group.finish();
}

fn bench_read(criterion: &mut Criterion) {
  let bytes: Vec<u8> = encoded(ImageFormat::BC3RgbaUnorm)
    .write_to_bytes()
    .expect("the file writes");
  let mut group = criterion.benchmark_group("dds/read");

  group.bench_function("bytes", |bencher| {
    bencher.iter(|| DdsFile::read_from_bytes(black_box(&bytes)).expect("the file reads"));
  });
  group.bench_function("metadata", |bencher| {
    bencher.iter(|| DdsFile::read_metadata_from_bytes(black_box(&bytes)).expect("the header reads"));
  });
  group.bench_function("write", |bencher| {
    let file: DdsFile = DdsFile::read_from_bytes(&bytes).expect("the file reads");

    bencher.iter(|| black_box(&file).write_to_bytes().expect("the file writes"));
  });

  group.finish();
}

bench_main!(bench_mip_chain, bench_encode, bench_decode, bench_read);
