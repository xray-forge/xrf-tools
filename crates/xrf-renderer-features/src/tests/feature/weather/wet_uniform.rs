use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderWetSurfaces;

use crate::feature::effects::rain::rain_uniform::RainUniform;
use crate::feature::weather::wet::wet_uniform::WetUniform;

// Every pattern must repeat a whole number of times within the rain's clock, or the clock's wrap would move it.
#[test]
fn the_wet_patterns_repeat_within_the_rains_clock_at_any_rate() {
  let patterns: Vec4 = WetUniform::get_patterns(&RenderWetSurfaces {
    splash: String::new(),
    flow: String::new(),
    splash_rate: 0.71313,
    flow_rate: 0.24681,
    flow_strength: 0.3,
    normal_lift: 0.1,
    distance: 20.0,
    gloss_gain: 0.8,
    least_albedo: 0.5,
    albedo_gain: 0.0,
  });
  let whole = |turns: f64| (turns - turns.round()).abs() < 1e-3;

  assert!(whole(RainUniform::CLOCK_PERIOD * f64::from(patterns.x)));
  assert!(whole(
    RainUniform::CLOCK_PERIOD * f64::from(patterns.y) / WetUniform::FLOW_SLIDE_STEPS
  ));
  assert!((patterns - Vec4::new(0.71313, 0.24681, 0.3, 0.1)).abs().max_element() < 0.003);
}
