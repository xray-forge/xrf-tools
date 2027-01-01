use xrf_renderer_contract::{RenderWaterMode, RenderWaterSettings};
use xrf_renderer_scene::fixtures::test_time::at;

use crate::feature::weather::water::water_uniform::WaterUniform;

#[test]
fn only_the_engines_water_lifts_by_its_wave() {
  let engine: RenderWaterSettings = RenderWaterSettings::default();

  assert_eq!(
    WaterUniform::new(&engine, 1.0, at(600.0)).wave_height,
    engine.wave_height
  );

  for mode in [RenderWaterMode::Refractive, RenderWaterMode::FlatColor] {
    let settings: RenderWaterSettings = RenderWaterSettings { mode, ..engine };

    assert_eq!(WaterUniform::new(&settings, 1.0, at(600.0)).wave_height, 0.0);
  }
}
