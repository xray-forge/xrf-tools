use crate::feature::image::bloom::render_bloom_mode::RenderBloomMode;
use crate::feature::image::bloom::render_mip_chain_bloom_settings::RenderMipChainBloomSettings;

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
