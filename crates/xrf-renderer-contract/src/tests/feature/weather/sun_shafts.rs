use crate::feature::weather::render_sun_shafts::RenderSunShafts;
use crate::lighting::weather::render_lighting::RenderLighting;

#[test]
fn lifts_the_density_by_its_floor() {
  let shafts: RenderSunShafts = RenderSunShafts { minimum: 0.2 };
  let lit = |density: f32| RenderLighting {
    sun_shafts: density,
    ..RenderLighting::default()
  };

  let none: RenderSunShafts = RenderSunShafts::default();

  assert_eq!(lit(0.4).get_sun_shafts(&none), 0.4);
  assert!((lit(0.0).get_sun_shafts(&shafts) - 0.2).abs() < 1e-6);
  assert!((lit(0.5).get_sun_shafts(&shafts) - 0.6).abs() < 1e-6);
}
