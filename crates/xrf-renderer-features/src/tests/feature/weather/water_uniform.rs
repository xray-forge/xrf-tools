use xrf_renderer_contract::{RenderWaterMode, RenderWaterSettings};
use xrf_renderer_scene::fixtures::test_time::at;

use crate::feature::weather::water::water_uniform::WaterUniform;

#[test]
fn only_water_that_reflects_the_sky_lifts_by_its_wave() {
  let sky_reflection: RenderWaterSettings = RenderWaterSettings::default();

  assert_eq!(
    WaterUniform::new(&sky_reflection, 1.0, at(600.0)).wave_height,
    sky_reflection.wave_height
  );

  for mode in [RenderWaterMode::Refractive, RenderWaterMode::FlatColor] {
    let settings: RenderWaterSettings = RenderWaterSettings { mode, ..sky_reflection };

    assert_eq!(WaterUniform::new(&settings, 1.0, at(600.0)).wave_height, 0.0);
  }
}
