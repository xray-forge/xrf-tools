//! The mip-chain bloom's stages and its place beside the engine's.

use xrf_math::glam::Vec4;

use crate::contract::feature::image::bloom::render_bloom_mode::RenderBloomMode;
use crate::contract::feature::image::bloom::render_mip_chain_bloom_settings::RenderMipChainBloomSettings;
use crate::contract::feature::image::display::render_image_corrections::RenderImageCorrections;
use crate::contract::view::render_view_options::RenderViewOptions;
use crate::feature::image::bloom::mip_chain::mip_chain_bloom_pass::MipChainBloomPass;
use crate::feature::image::bloom::mip_chain::mip_chain_bloom_uniform::MipChainBloomUniform;
use crate::feature::image::present::present_frame::PresentFrame;
use crate::feature::image::present::present_uniform::PresentUniform;

fn mip_chain() -> RenderMipChainBloomSettings {
  RenderMipChainBloomSettings {
    mode: RenderBloomMode::MipChain,
    ..RenderMipChainBloomSettings::default()
  }
}

fn options_with(bloom: RenderMipChainBloomSettings) -> RenderViewOptions {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.mode.is_lit = true;
  options.features.mip_chain_bloom = bloom;

  options
}

#[test]
fn ships_the_separable_bloom_with_the_mip_chain_strengths() {
  let defaults: RenderMipChainBloomSettings = RenderMipChainBloomSettings::default();

  assert_eq!(defaults.mode, RenderBloomMode::Separable);
  assert_eq!(
    (
      defaults.threshold,
      defaults.exposure,
      defaults.blur,
      defaults.vibrance,
      defaults.sky
    ),
    (5.0, 3.0, 3.0, 1.0, 0.6)
  );
  assert!(!defaults.is_mip_chain());
}

// No pass runs while the engine's bloom is asked for, unlit or in wireframe.
#[test]
fn blooms_only_a_mip_chain_lit_and_solid() {
  assert_eq!(
    MipChainBloomUniform::for_view(&options_with(mip_chain())),
    Some(mip_chain())
  );
  assert_eq!(
    MipChainBloomUniform::for_view(&options_with(RenderMipChainBloomSettings::default())),
    None
  );

  let mut unlit: RenderViewOptions = options_with(mip_chain());

  unlit.mode.is_lit = false;

  assert_eq!(MipChainBloomUniform::for_view(&unlit), None);

  let mut wireframe: RenderViewOptions = options_with(mip_chain());

  wireframe.mode.is_wireframe = true;

  assert_eq!(MipChainBloomUniform::for_view(&wireframe), None);
}

// Half the frame, then halved six times in all, rounding up and never under a texel; a pass named for each.
#[test]
fn halves_six_times_below_the_frame_and_names_every_stage() {
  let sizes: Vec<(u32, u32)> = (1..=MipChainBloomUniform::LEVELS as u32)
    .map(|level| MipChainBloomUniform::get_level_size((1001, 63), level))
    .collect();

  assert_eq!(sizes, [(501, 32), (251, 16), (126, 8), (63, 4), (32, 2), (16, 1)]);
  assert_eq!(MipChainBloomPass::HALVE_PASSES.len(), MipChainBloomUniform::LEVELS);
  assert_eq!(MipChainBloomPass::DOUBLE_PASSES.len(), MipChainBloomUniform::LEVELS - 1);
}

#[test]
fn writes_each_stages_sizes_way_and_strengths() {
  let stage: MipChainBloomUniform = MipChainBloomUniform::new((500, 250), (1000, 500), &mip_chain());

  assert_eq!(stage.size, Vec4::new(500.0, 250.0, 1000.0, 500.0));
  assert_eq!(stage.spread, Vec4::new(0.0, 0.0, 3.0, 0.0));
  assert_eq!(stage.strengths, Vec4::new(5.0, 3.0, 0.6, 1.0));
  assert_eq!(stage.across().spread, Vec4::new(1.0 / 500.0, 0.0, 3.0, 0.0));
  assert_eq!(stage.down().spread, Vec4::new(0.0, 1.0 / 250.0, 3.0, 0.0));
}

// The present screens the mip-chain bloom in the engine's place.
#[test]
fn tells_the_present_which_bloom_it_lays_over_the_frame() {
  let present = |is_bloomed: bool| {
    PresentUniform::new(
      PresentFrame {
        is_bloomed,
        ..PresentFrame::default()
      },
      &RenderImageCorrections::default(),
    )
  };

  assert_eq!(present(false).is_bloomed, 0);
  assert_eq!(present(true).is_bloomed, 1);
  assert_eq!(present(false).with_mip_chain_bloom().is_bloomed, 2);
}
