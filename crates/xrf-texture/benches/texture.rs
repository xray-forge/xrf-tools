//! What generating a bump pair, reducing a descriptor's own mip chains and measuring textures cost, over pictures
//! made here.
//!
//! The pictures are synthetic so the figures follow the crate rather than one texture: broad gradients under a byte of
//! hashed noise, so a height has slopes everywhere and the bump's normals search as they do on an authored one. The
//! bump pair and the chains are built at [`SIDE`]; the measures read [`MEASURED_SIDE`], the level they decode at most.
//!
//! The bump pair is handed to a writer that keeps nothing, so the figure is the generation and not the disk.

use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use xrf_dds::{DdsFile, DdsMipChain, DdsMipFilter, DdsMipmaps, Quality, Rgba, RgbaImage};
use xrf_error::XrfResult;
use xrf_job::JobHandle;
use xrf_texture::{
  BuildTextureAdvancedChain, BuildTextureFade, BumpAlignment, GenerateBumpFormat, GenerateBumpGloss,
  GenerateBumpOptions, GenerateBumpProcessor, TextureAlbedo, TextureFileWriter,
};

/// Texels a side of a picture a texture is built from.
const SIDE: u32 = 1024;

/// Texels a side of a level a measure reads, [`BumpAlignment::MEASURED_SIDE`] and [`TextureAlbedo::MEASURED_SIDE`].
const MEASURED_SIDE: u32 = 512;

/// A writer that keeps nothing.
struct DiscardingWriter;

impl TextureFileWriter for DiscardingWriter {
  fn write(&mut self, _: &Path, file: &DdsFile) -> XrfResult {
    black_box(file);

    Ok(())
  }
}

/// One texel of a `side` square picture: a gradient per channel, each running its own way, and a hashed byte of noise
/// over it.
fn texel(side: u32, x: u32, y: u32) -> Rgba<u8> {
  let noise: u32 = (x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77)).wrapping_mul(0xC2B2_AE3D) >> 24;
  let gradient = |value: u32| ((value * 255 / (2 * side)) + (noise & 0x1F)) as u8;

  Rgba([
    gradient(x + y),
    gradient(x + side - y),
    gradient(2 * x),
    gradient(2 * y).wrapping_add(noise as u8 >> 2),
  ])
}

fn picture(side: u32) -> RgbaImage {
  RgbaImage::from_fn(side, side, |x, y| texel(side, x, y))
}

fn bench_bump(criterion: &mut Criterion) {
  let height: RgbaImage = picture(SIDE);

  criterion.bench_function("texture/bump/generate", |bencher| {
    bencher.iter_batched(
      || GenerateBumpOptions {
        job: JobHandle::inert(),
        bump: PathBuf::from("bench_bump"),
        height: height.clone(),
        gloss: GenerateBumpGloss::HeightAlpha,
        normal_map: None,
        virtual_height: GenerateBumpOptions::DEFAULT_VIRTUAL_HEIGHT,
        mip_filter: DdsMipFilter::Box,
        format: GenerateBumpFormat::Bc3,
        quality: Quality::Fast,
      },
      |options| GenerateBumpProcessor::generate_into(&options, &mut DiscardingWriter).expect("the pair generates"),
      BatchSize::LargeInput,
    );
  });
}

fn bench_chains(criterion: &mut Criterion) {
  let base: RgbaImage = picture(SIDE);
  let fade: BuildTextureFade = BuildTextureFade {
    fade_color: 0xFF80_8080,
    fade_amount: 25,
    fade_delay: 2,
    is_fading_color: true,
    is_fading_alpha: true,
  };
  let advanced: BuildTextureAdvancedChain = BuildTextureAdvancedChain { fade };
  let chain: DdsMipChain =
    DdsMipChain::build(base.clone(), DdsMipmaps::Filtered(DdsMipFilter::Box)).expect("a chain builds");
  let mut group = criterion.benchmark_group("texture/chain");

  group.bench_function("advanced", |bencher| {
    bencher.iter(|| advanced.build(black_box(&base)).expect("the chain builds"));
  });
  group.bench_function("fade", |bencher| {
    bencher.iter_batched(
      || DdsMipChain::from_levels(chain.levels().to_vec()).expect("the chain copies"),
      |chain| fade.fade_chain(chain).expect("the chain fades"),
      BatchSize::LargeInput,
    );
  });

  group.finish();
}

fn bench_measures(criterion: &mut Criterion) {
  let diffuse: RgbaImage = picture(MEASURED_SIDE);
  // A bump that is not the diffuse's, so no correlation is trivially one.
  let bump: RgbaImage = RgbaImage::from_fn(MEASURED_SIDE, MEASURED_SIDE, |x, y| {
    texel(MEASURED_SIDE, y, MEASURED_SIDE - 1 - x)
  });
  let sizes: [u32; 2] = [MEASURED_SIDE, MEASURED_SIDE];
  let mut group = criterion.benchmark_group("texture/measure");

  group.bench_function("bump_alignment", |bencher| {
    bencher.iter(|| BumpAlignment::measure(sizes, black_box(&diffuse), sizes, black_box(&bump)));
  });
  group.bench_function("albedo", |bencher| {
    bencher.iter(|| TextureAlbedo::measure(black_box(&diffuse), Some(128)));
  });

  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_bump, bench_chains, bench_measures
}
criterion_main!(benches);
