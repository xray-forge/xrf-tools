use std::sync::Arc;

use xrf_environment::{
  WeatherDescriptor, WeatherMix, WeatherMixPoint, WeatherMixer, WeatherPlayedKeyframe, WeatherSunSource,
};
use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::{RenderDaylight, RenderFoliageSway, RenderLighting, RenderSkyCubes, RenderSkyKind};

use crate::level::ambient::ambient_gust::AmbientGust;
use crate::level::ambient::grass_swing::GrassSwing;
use crate::tests::fixtures::{NOON, keyframe};
use crate::weather::weather_daylight::WeatherDaylight;
use crate::weather::weather_lighting::WeatherLighting;

fn light(keyframe: WeatherDescriptor) -> RenderLighting {
  let pair: [WeatherPlayedKeyframe; 2] = [(); 2].map(|()| WeatherPlayedKeyframe::of(Arc::new(keyframe.clone())));
  let mix: WeatherMix = WeatherMixer {
    engine: Default::default(),
    sun: WeatherSunSource::Authored,
    modifiers: &[],
  }
  .mix(
    &[keyframe],
    WeatherMixPoint {
      time: NOON as f32,
      view: [0.0; 3],
    },
  )
  .unwrap();

  WeatherLighting::of(&mix, &pair, Default::default())
}

#[test]
fn gives_the_light_at_the_strength_the_engine_binds_it() {
  let noon: RenderLighting = light(keyframe(NOON, 0.5));

  assert_eq!(noon.sun_color, Vec3::splat(0.5));
  assert!(noon.sky_light_color.distance(Vec3::splat(1.6)) < 1e-5);
  assert!(noon.ambient_color.distance(Vec3::splat(0.04)) < 1e-6);

  let dark: RenderLighting = light(WeatherDescriptor {
    ambient_color: [0.0; 3],
    ..keyframe(NOON, 0.5)
  });

  assert_eq!(dark.ambient_color, Vec3::splat(0.001));
}

// `w_clear1` authors a height of 6.2° at 06:30 and 19:30.
#[test]
fn the_clock_stands_the_sun_where_the_cycles_do() {
  let height = |hours: f32| WeatherDaylight::get_sun_elevation(hours * 3600.0);

  assert!((height(13.0) - 53.4).abs() < 0.2);
  assert!((height(6.5) - 6.2).abs() < 1.0);
  assert!((height(19.5) - 6.2).abs() < 1.0);
  assert!(height(5.5) < -0.833);
  assert!(height(6.0) > -0.833);
  assert!(height(1.0) < -12.0);
}

#[test]
fn a_moons_flare_makes_the_light_the_moons() {
  let moon: RenderDaylight = WeatherDaylight::of(3600.0, Some("moon_full_clear"));
  let sun: RenderDaylight = WeatherDaylight::of(13.0 * 3600.0, Some("clear_day"));

  assert!(moon.is_moonlight && moon.clear_level == 0.09);
  assert!(!sun.is_moonlight && sun.clear_level == 1.0);
  assert!(!WeatherDaylight::of(3600.0, None).is_moonlight);
}

#[test]
fn without_a_weather_it_is_noon_of_the_clear_default_with_its_sky() {
  let noon: RenderLighting = WeatherLighting::of_noon();
  let RenderSkyKind::Cubes(RenderSkyCubes {
    textures, irradiance, ..
  }) = &noon.sky.kind;

  assert!(textures.iter().all(|it| it.as_deref() == Some(r"sky\sky_7_cube")));
  assert!(
    irradiance
      .iter()
      .all(|it| it.as_deref() == Some(r"sky\sky_7_cube#small"))
  );
  assert!((WeatherDaylight::get_sun_elevation(NOON as f32) - noon.daylight.sun_elevation).abs() < 1e-3);
}

// The engine's `trees_wave` and its grass run along the engine's axes, whose `z` is negated in renderer space.
#[test]
fn foliage_sways_in_metres_and_seconds() {
  let trees: RenderFoliageSway = light(keyframe(NOON, 1.0)).tree_sway.unwrap();

  assert_eq!((trees.amplitude, trees.turn_period), (0.005, 10.0));
  assert!(
    trees
      .wave_vector
      .distance(Vec3::new(0.1, 0.01, -0.11) / std::f32::consts::TAU)
      < 1e-7
  );
  assert!((trees.wave_frequency - 0.159_155).abs() < 1e-6);

  let [broad, quick]: [RenderFoliageSway; 2] = GrassSwing::get_sways(0.5);

  // Half the normal swing and half the fast one.
  assert!(Vec2::new(broad.amplitude, quick.amplitude).distance(Vec2::new(0.225, 0.125)) < 1e-6);
  assert!(Vec2::new(broad.turn_period, quick.turn_period).distance(Vec2::new(17.5, 0.75)) < 1e-5);
  assert!(broad.wave_vector.z < 0.0 && quick.wave_vector.z < 0.0);
}

#[test]
fn the_rains_gust_is_a_speed() {
  let gust: AmbientGust = AmbientGust {
    rain: -0.5,
    ..AmbientGust::default()
  };

  assert_eq!(gust.get_rain_speed(), -10.0);
}
