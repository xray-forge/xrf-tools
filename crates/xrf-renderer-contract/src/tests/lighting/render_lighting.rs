use xrf_math::glam::Vec3;

use crate::feature::lighting::model::render_light_scales::RenderLightScales;
use crate::lighting::sun::sun_direction::get_renderer_sun_direction;
use crate::lighting::weather::render_lighting::RenderLighting;

fn assert_near(actual: Vec3, expected: [f32; 3]) {
  assert!(
    actual.distance(Vec3::from_array(expected)) < 1e-6,
    "{actual:?} is not {expected:?}"
  );
}

#[test]
fn default_lighting_is_noon_of_default_clear() {
  let lighting: RenderLighting = RenderLighting::default();

  assert_near(lighting.sun_direction, [0.808_504_3, -0.5, -0.310_356]);
  assert_near(lighting.get_sun_direction(), [0.808_504_3, -0.5, -0.310_356]);
  assert_near(lighting.sun_color, [0.905_882, 0.839_216, 0.694_118]);
  assert_near(lighting.sky_irradiance, [0.5, 0.511, 0.548]);
  assert!((lighting.get_sun_specular(&RenderLightScales::default()) - 3.484_544_3).abs() < 1e-6);
  assert_near(lighting.get_ambient(&RenderLightScales::default()), [0.04, 0.04, 0.04]);
  assert_near(
    lighting.get_environment(&RenderLightScales::default()),
    [1.882_372, 1.474_528, 1.317_668],
  );
}

#[test]
fn sun_specular_is_linear_past_one() {
  let lighting: RenderLighting = RenderLighting {
    sun_color: Vec3::new(2.0, 1.5, 1.0),
    ..RenderLighting::default()
  };

  assert_eq!(lighting.get_sun_specular(&RenderLightScales::default()), 6.0);
}

// The shipped console's `r2_sun_lumscale 2`: the sun twice as bright, its specular from the scaled colour (linear past
// one); the hemisphere and ambient by their own.
#[test]
fn the_games_console_scales_the_sun_hemisphere_and_ambient() {
  let lighting: RenderLighting = RenderLighting::default();
  let scales: RenderLightScales = RenderLightScales {
    sun: 2.0,
    hemi: 0.5,
    ambient: 3.0,
  };

  assert_near(lighting.get_sun_color(&scales), [1.811_764, 1.678_432, 1.388_236]);
  assert!((lighting.get_sun_specular(&scales) - 6.504_576).abs() < 1e-4);
  assert_near(lighting.get_environment(&scales), [0.941_186, 0.737_264, 0.658_834]);
  assert_near(lighting.get_ambient(&scales), [0.12, 0.12, 0.12]);
}

#[test]
fn ambient_never_falls_below_its_floor() {
  let lighting: RenderLighting = RenderLighting {
    ambient_color: Vec3::ZERO,
    ..RenderLighting::default()
  };

  assert_eq!(lighting.get_ambient(&RenderLightScales::default()), Vec3::splat(0.001));
}

#[test]
fn sun_direction_normalises_and_leaves_zero_alone() {
  let long: RenderLighting = RenderLighting {
    sun_direction: Vec3::new(0.0, -4.0, 0.0),
    ..RenderLighting::default()
  };
  let zero: RenderLighting = RenderLighting {
    sun_direction: Vec3::ZERO,
    ..RenderLighting::default()
  };

  assert_eq!(long.get_sun_direction(), Vec3::NEG_Y);
  assert_eq!(zero.get_sun_direction(), Vec3::ZERO);
}

#[test]
fn sun_direction_takes_heading_then_pitch_with_z_negated() {
  assert_near(get_renderer_sun_direction(0.0, 0.0), [0.0, 0.0, -1.0]);
  assert_near(get_renderer_sun_direction(90.0, 0.0), [-1.0, 0.0, 0.0]);
  assert_near(get_renderer_sun_direction(0.0, -90.0), [0.0, -1.0, 0.0]);
  assert_near(get_renderer_sun_direction(45.0, -45.0), [-0.5, -0.707_106_77, -0.5]);
}
