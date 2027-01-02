use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderDaylight, RenderLighting, RenderRainfall, luminance};

use crate::lighting::unit::daylight::Daylight;

const NOON: f32 = 53.4;

fn weather(height: f32, colour: f32, daylight: RenderDaylight) -> RenderLighting {
  let (sine, cosine): (f32, f32) = height.to_radians().sin_cos();

  RenderLighting {
    sun_direction: Vec3::new(0.0, -sine, -cosine),
    sun_color: Vec3::splat(colour),
    daylight,
    ..RenderLighting::default()
  }
}

fn day(colour: f32) -> RenderLighting {
  weather(
    NOON,
    colour,
    RenderDaylight {
      sun_elevation: NOON,
      is_moonlight: false,
      clear_level: 1.0,
    },
  )
}

fn night(colour: f32, is_moonlight: bool) -> RenderLighting {
  weather(
    30.0,
    colour,
    RenderDaylight {
      sun_elevation: -23.0,
      is_moonlight,
      clear_level: 0.1,
    },
  )
}

#[test]
fn a_clear_atmosphere_dims_and_reddens_a_low_sun() {
  let zenith: Vec3 = Daylight::get_transmittance(90.0) * 128_000.0;
  let low: Vec3 = Daylight::get_transmittance(6.0) * 128_000.0;

  assert!((95_000.0..110_000.0).contains(&luminance(zenith)), "{zenith}");
  assert!(zenith.x > zenith.y && zenith.y > zenith.z);
  assert!((15_000.0..40_000.0).contains(&luminance(low)), "{low}");
  assert!(low.x > 5.0 * low.z, "{low}");
  assert_eq!(Daylight::get_transmittance(-1.0), Vec3::ZERO);
}

#[test]
fn the_clear_sky_falls_through_the_twilights() {
  assert_eq!(Daylight::get_clear_sky(-30.0), 0.001);
  assert!((Daylight::get_clear_sky(0.0) - 400.0).abs() < 1e-2);
  assert!((Daylight::get_clear_sky(-9.0) - (3.4_f32 * 0.008).sqrt()).abs() < 1e-3);

  let mut last: f32 = 0.0;

  for height in -20..=90 {
    let sky: f32 = Daylight::get_clear_sky(height as f32);

    assert!(sky >= last, "{height}");
    last = sky;
  }
}

#[test]
fn the_weather_keeps_its_clouds_and_its_moon() {
  let clear: Daylight = Daylight::of(&day(1.0), 0.0);
  let clouded: Daylight = Daylight::of(&day(0.25), 0.0);
  let mut raining: RenderLighting = day(0.0);

  raining.rain = Some(RenderRainfall {
    color: Vec3::ONE,
    density: 1.0,
  });

  let rain: Daylight = Daylight::of(&raining, 0.0);
  let moon: Daylight = Daylight::of(&night(0.1, true), 0.0);
  let dark: Daylight = Daylight::of(&night(0.0, false), 0.0);

  assert!((luminance(clouded.sun) / luminance(clear.sun) - 0.25).abs() < 1e-4);
  assert!(clouded.sky > clear.sky && rain.sky < clear.sky);
  assert!((0.1..0.3).contains(&luminance(moon.sun)), "{}", moon.sun);
  assert!(moon.sky > dark.sky && moon.sky < 0.1);
  assert_eq!(dark.sun, Vec3::ZERO);
}

#[test]
fn the_tint_keeps_the_strength_and_takes_the_weathers_hue() {
  let mut lighting: RenderLighting = day(1.0);

  lighting.sun_color = Vec3::new(1.0, 0.8, 0.65);

  let physical: Daylight = Daylight::of(&lighting, 0.0);
  let authored: Daylight = Daylight::of(&lighting, 1.0);

  assert!((luminance(authored.sun) - luminance(physical.sun)).abs() / luminance(physical.sun) < 1e-4);
  assert!(authored.sun.z / authored.sun.x < physical.sun.z / physical.sun.x);
}
