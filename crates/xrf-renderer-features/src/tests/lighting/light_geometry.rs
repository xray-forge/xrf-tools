use std::f32::consts::{PI, SQRT_2};

use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{
  RenderLight, RenderLightShafts, RenderLightSpot, RenderLightVolumetrics, RenderLightsSettings,
};
use xrf_renderer_scene::fixtures::test_light::{create_point_light, create_spot_light};
use xrf_renderer_scene::{LightBasis, get_light_shadow_tile_size};

use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::feature::lighting::lights::records::light_shafts::LightShafts;

// The inverse square gives a point `r²/d²` of the colour, so without compensation a jittering range flashes the whole
// pool of light.
#[test]
fn an_idle_lights_jitter_leaves_its_inverse_square_strength_alone() {
  let range: f32 = 4.0;
  let distance: f32 = 1.5;
  let given =
    |jittered: f32| LightsFeature::get_range_hold(range, jittered) * jittered * jittered / (distance * distance);

  for jittered in [3.0_f32, 4.0, 5.0] {
    assert!(
      (given(jittered) - range * range / (distance * distance)).abs() < 1e-5,
      "{jittered}"
    );
  }

  assert_eq!(LightsFeature::get_range_hold(range, range), 1.0);
  assert_eq!(LightsFeature::get_range_hold(range, 0.0), 1.0);
}

fn point() -> RenderLight {
  RenderLight {
    position: Vec3::new(1.0, 2.0, 3.0),
    ..create_point_light(4.0)
  }
}

fn spot(cone: f32) -> RenderLight {
  create_spot_light(10.0, cone)
}

fn spot_along(direction: Vec3, right: Vec3) -> RenderLight {
  let light: RenderLight = spot(1.0);

  RenderLight {
    spot: light.spot.map(|spot| RenderLightSpot {
      direction,
      right,
      ..spot
    }),
    ..light
  }
}

fn near(a: f32, b: f32) -> bool {
  (a - b).abs() < 1e-4
}

#[test]
fn light_bounds_a_point_by_its_range_as_far_as_it_strays() {
  let light: RenderLight = RenderLight {
    max_range: 5.0,
    ..point()
  };
  let bound: Vec4 = LightBasis::of(&light).get_bound(&light);

  assert_eq!(bound, Vec4::new(1.0, 2.0, 3.0, 5.0));
}

#[test]
fn light_bounds_a_narrow_spot_through_its_apex_and_a_wide_one_by_its_rim() {
  let bound = |cone: f32| -> Vec4 {
    let light: RenderLight = spot(cone);

    LightBasis::of(&light).get_bound(&light)
  };
  let narrow: Vec4 = bound(PI / 4.0);
  let wide: Vec4 = bound(PI * 0.8);
  let below: Vec4 = bound(PI / 2.0 - 1e-4);
  let above: Vec4 = bound(PI / 2.0 + 1e-4);

  assert!(near(narrow.w, 10.0 / (2.0 * (PI / 8.0).cos())));
  assert!(near(narrow.z, -narrow.w));
  assert!(near(wide.w, 10.0 * (PI * 0.4).sin()));
  assert!((below.w - 10.0 / SQRT_2).abs() < 1e-3);
  assert!((above.w - below.w).abs() < 1e-2 && (above.z - below.z).abs() < 1e-2);
}

#[test]
fn light_fades_by_a_sphere_around_its_cone() {
  let narrow_light: RenderLight = spot(PI / 3.0);
  let wide_light: RenderLight = spot(PI * 2.0 / 3.0);
  let narrow: Vec4 = LightBasis::of(&narrow_light).get_spatial_sphere(&narrow_light);
  let wide: Vec4 = LightBasis::of(&wide_light).get_spatial_sphere(&wide_light);

  assert!(near(narrow.w, 10.0 / (2.0 * (PI / 6.0).cos().powi(2))));
  assert!(near(narrow.z, -narrow.w));
  assert!(near(wide.w, 10.0 * (PI / 3.0).tan()));
  assert!(near(wide.z, -10.0));
  assert_eq!(LightBasis::of(&point()).get_spatial_sphere(&point()).w, 4.0);
}

fn with_shafts(light: RenderLight, is_enabled: bool) -> RenderLight {
  RenderLight {
    volumetrics: RenderLightVolumetrics {
      is_enabled,
      intensity: 2.0,
      fade_start: 20.0,
      fade_rate: 0.01,
    },
    ..light
  }
}

#[test]
fn light_shafts_scatter_their_light_over_the_width_of_the_lights_reach() {
  let density = |light: &RenderLight, distance: f32| {
    let basis: LightBasis = LightBasis::of(light);

    LightShafts::find_density(
      light,
      &basis,
      basis.position + Vec3::X * distance,
      &RenderLightsSettings::default(),
    )
  };
  let light: RenderLight = with_shafts(point(), true);

  assert!(near(density(&light, 0.0).unwrap(), 2.0 / 8.0));
  assert!(near(density(&light, 70.0).unwrap(), 0.5 * 2.0 / 8.0), "half faded");
  assert_eq!(density(&light, 200.0), None, "faded out");

  let cone: RenderLight = with_shafts(spot(PI * 2.0 / 3.0), true);

  assert!(near(
    density(&cone, 0.0).unwrap(),
    2.0 / (2.0 * LightBasis::of(&cone).get_spatial_sphere(&cone).w)
  ));
}

#[test]
fn light_shafts_follow_the_views_choice_and_strength() {
  let density = |is_enabled: bool, settings: RenderLightsSettings| {
    let light: RenderLight = with_shafts(point(), is_enabled);

    LightShafts::find_density(&light, &LightBasis::of(&light), light.position, &settings)
  };
  let every: RenderLightsSettings = RenderLightsSettings {
    shafts: RenderLightShafts::Shadowed,
    ..RenderLightsSettings::default()
  };

  assert_eq!(density(false, RenderLightsSettings::default()), None);
  assert!(near(density(false, every).unwrap(), 2.0 / 8.0));
  assert!(near(
    density(
      true,
      RenderLightsSettings {
        shaft_strength: 2.5,
        ..every
      }
    )
    .unwrap(),
    2.5 * 2.0 / 8.0
  ));
  assert_eq!(
    density(
      true,
      RenderLightsSettings {
        is_volumetric: false,
        ..every
      }
    ),
    None
  );
  assert_eq!(
    density(
      true,
      RenderLightsSettings {
        shaft_strength: 0.0,
        ..every
      }
    ),
    None
  );
}

#[test]
fn light_basis_makes_the_given_right_square_to_the_direction() {
  let basis: LightBasis = LightBasis::of(&spot_along(Vec3::NEG_Y, Vec3::new(1.0, 0.5, 0.0)));

  assert!(near(basis.right.x, 1.0) && near(basis.right.y, 0.0));
  assert!(near(basis.up.z, -1.0));
}

#[test]
fn light_basis_takes_the_worlds_up_or_forward_where_a_spot_gives_no_right() {
  let level: LightBasis = LightBasis::of(&spot_along(Vec3::NEG_Z, Vec3::ZERO));
  let down: LightBasis = LightBasis::of(&spot_along(Vec3::NEG_Y, Vec3::ZERO));

  for basis in [level, down] {
    assert!(near(basis.right.length(), 1.0) && near(basis.up.length(), 1.0));
    assert!(near(basis.right.dot(basis.direction), 0.0) && near(basis.up.dot(basis.direction), 0.0));
  }

  assert!(near(level.up.y, 1.0));
  assert!(near(down.up.z.abs(), 1.0));
}

#[test]
fn light_fades_by_get_lod_between_the_thresholds() {
  let sphere: Vec4 = Vec4::new(0.0, 0.0, -10.0, 2.0);
  let area: f32 = 0.5 * 2.0 / 100.0;

  assert!(near(
    LightBasis::get_light_lod(sphere, Vec3::ZERO, 0.02, 0.001),
    ((area - 0.001) / (0.02 - 0.001)).sqrt()
  ));
  assert_eq!(LightBasis::get_light_lod(sphere, Vec3::ZERO, 0.002, 0.001), 1.0);
  assert_eq!(LightBasis::get_light_lod(sphere, Vec3::ZERO, 0.5, 0.1), 0.0);
}

#[test]
fn light_intensity_averages_the_colours_mean_and_luminance() {
  assert!(near(LightBasis::get_light_intensity(Vec3::ONE), 1.0));
  assert!(near(
    LightBasis::get_light_intensity(Vec3::Y),
    f32::midpoint(1.0 / 3.0, 0.7154)
  ));
}

#[test]
fn light_shadow_tiles_take_the_nearest_power_of_two_within_bounds() {
  assert_eq!(get_light_shadow_tile_size(700.0), 512);
  assert_eq!(get_light_shadow_tile_size(800.0), 1024);
  assert_eq!(get_light_shadow_tile_size(1536.0), 1024);
  assert_eq!(get_light_shadow_tile_size(5.0), 32);
}
