use xrf_engine_target::XrayEngine;

use crate::feature::weather::render_sun_shafts::RenderSunShafts;
use crate::lighting::weather::render_lighting::RenderLighting;

// The extended engine's `r2_sunshafts_min` lifts the mixed density on any engine; zero leaves it.
#[test]
fn lifts_the_density_by_its_floor() {
  let shafts: RenderSunShafts = RenderSunShafts {
    steps: RenderSunShafts::STEPS,
    minimum: 0.2,
  };
  let lit = |engine: XrayEngine, density: f32| RenderLighting {
    engine,
    sun_shafts: density,
    ..RenderLighting::default()
  };

  let none: RenderSunShafts = RenderSunShafts { minimum: 0.0, ..shafts };

  assert_eq!(
    RenderSunShafts::default().steps,
    30,
    "the extended engine's high quality"
  );
  assert_eq!(lit(XrayEngine::Vanilla, 0.4).get_sun_shafts(&none), 0.4);
  assert!((lit(XrayEngine::Vanilla, 0.0).get_sun_shafts(&shafts) - 0.2).abs() < 1e-6);
  assert!((lit(XrayEngine::Extended, 0.5).get_sun_shafts(&shafts) - 0.6).abs() < 1e-6);
}
