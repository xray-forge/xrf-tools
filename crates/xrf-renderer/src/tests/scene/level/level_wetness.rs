use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderLighting, RenderRainSettings, RenderRainfall};

use crate::scene::level::wetness::level_wetness::LevelWetness;
use crate::tests::support::test_time::at;

fn raining(density: f32) -> RenderLighting {
  RenderLighting {
    rain: Some(RenderRainfall {
      color: Vec3::ONE,
      density,
    }),
    ..RenderLighting::default()
  }
}

// The level is dry before any rain, and advancing it again at the same clock, as for a second view, changes nothing.
#[test]
fn keeps_the_rain_it_was_moved_on_by() {
  let mut level: LevelWetness = LevelWetness::default();
  let settings: RenderRainSettings = RenderRainSettings::default();

  assert_eq!(level.get_wetness().get(), 0.0);
  assert_eq!(level.get_puddles(), (0.0, 0.0, 0.0));

  level.advance(&raining(1.0), &settings, at(0.0));
  level.advance(&raining(1.0), &settings, at(60.0));

  let wetness: f32 = level.get_wetness().get();
  let puddles: (f32, f32, f32) = level.get_puddles();

  assert!(wetness > 0.0 && puddles.0 > 0.0);

  level.advance(&RenderLighting::default(), &settings, at(60.0));

  assert_eq!(level.get_wetness().get(), wetness);
  assert_eq!(level.get_puddles(), puddles);
}

// Wetting at a faster pace equals the game's own pace over as many times as long.
#[test]
fn a_faster_pace_wets_and_fills_as_a_longer_rain() {
  let settings: RenderRainSettings = RenderRainSettings::default();
  let paced: RenderRainSettings = RenderRainSettings {
    pace: 100.0,
    ..settings
  };
  let (mut slow, mut fast): (LevelWetness, LevelWetness) = (LevelWetness::default(), LevelWetness::default());

  for (level, settings, span) in [(&mut slow, &settings, 100.0), (&mut fast, &paced, 1.0)] {
    level.advance(&raining(0.6), settings, at(0.0));
    level.advance(&raining(0.6), settings, at(span));
  }

  assert!((slow.get_wetness().get() - fast.get_wetness().get()).abs() < 1e-5);
  assert!((slow.get_puddles().0 - fast.get_puddles().0).abs() < 1e-5);
  assert!(fast.get_puddles().0 > 0.0);
}
