use xrf_math::glam::Vec3;

use crate::feature::lighting::model::render_light_scales::RenderLightScales;
use crate::lighting::weather::render_lighting::RenderLighting;
use crate::lighting::weather::render_sky::RenderSky;
use crate::view::asset::render_asset_lighting::RenderAssetLighting;

fn assert_near(actual: Vec3, expected: [f32; 3]) {
  assert!(
    actual.distance(Vec3::from_array(expected)) < 1e-6,
    "{actual:?} is not {expected:?}"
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

// The sun's specular comes from the scaled colour, linear above one.
#[test]
fn a_look_scales_the_sun_the_sky_and_the_ambient() {
  let lighting: RenderLighting = RenderLighting {
    sun_color: Vec3::new(0.9, 0.8, 0.7),
    sky_light_color: Vec3::new(1.8, 1.4, 1.3),
    ambient_color: Vec3::splat(0.04),
    ..RenderLighting::default()
  };
  let scales: RenderLightScales = RenderLightScales {
    sun: 2.0,
    sky_light: 0.5,
    ambient: 3.0,
  };

  assert_near(lighting.get_sun_color(&scales), [1.8, 1.6, 1.4]);
  assert!((lighting.get_sun_specular(&scales) - 6.4).abs() < 1e-5);
  assert_near(lighting.get_sky_light(&scales), [0.9, 0.7, 0.65]);
  assert_near(lighting.get_ambient(&scales), [0.12, 0.12, 0.12]);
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
fn an_unlit_asset_keeps_a_trace_of_ambient_under_the_sky_it_is_given() {
  let sky: RenderSky = RenderSky {
    blend: 0.5,
    ..RenderSky::default()
  };
  let unlit: RenderLighting = RenderLighting::for_asset(
    &RenderAssetLighting {
      sun_elevation: 45.0,
      sun_azimuth: 0.0,
      sun_intensity: 0.0,
      sun_color: [1.0; 3],
      ambient_intensity: 0.0,
      ambient_color: [1.0; 3],
    },
    &sky,
  );

  assert_eq!(unlit.sun_color, Vec3::ZERO);
  assert_eq!(unlit.ambient_color, Vec3::splat(0.001));
  assert_eq!(unlit.sky, sky);
}
