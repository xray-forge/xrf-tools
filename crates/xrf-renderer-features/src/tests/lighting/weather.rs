use xrf_math::glam::{Vec2, Vec3, Vec4};
use xrf_renderer_contract::{
  AmbientGust, RENDER_STRONGEST_WIND, RenderFoliageSettings, RenderRainDropsMode, RenderRainfall,
  RenderRefractiveWaterSettings, RenderTreeWind, RenderWind,
};
use xrf_renderer_scene::LevelTime;
use xrf_renderer_scene::fixtures::test_time::at;
use xrf_renderer_scene::fixtures::test_time::frame_at;

use crate::feature::effects::rain::rain_fall::RainFall;
use crate::feature::effects::rain::rain_frame::RainFrame;
use crate::feature::effects::rain::rain_uniform::RainUniform;
use crate::feature::effects::rain::rings::rain_rings::RainRings;
use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::scene::wind::foliage_motion::FoliageMotion;
use crate::feature::scene::wind::foliage_wind::FoliageWind;
use crate::feature::scene::wind::foliage_wind_values::FoliageWindValues;
use crate::feature::scene::wind::wind_uniform::WindUniform;
use crate::feature::weather::water::refractive::water_flow::WaterFlow;
use crate::feature::weather::water::refractive::water_weather::WaterWeather;
use crate::feature::weather::wet::wet_uniform::WetUniform;

#[test]
fn draws_the_engine_s_streaks_and_the_refractive_drops_each_by_its_look() {
  let rain = |drops: RenderRainDropsMode, density: f32| {
    falling_rain(Falling {
      drops,
      density,
      ..Falling::default()
    })
  };
  let streaks: RainUniform = rain(RenderRainDropsMode::Streaks, 1.0);
  let drops: RainUniform = rain(RenderRainDropsMode::RefractiveDrops, 1.0);

  // A hundredth of the 2,500 streaks and of the 6,000 drops in the lightest rain.
  assert_eq!(rain(RenderRainDropsMode::Streaks, 0.0).count, 25);
  assert_eq!(streaks.count, RainUniform::STREAKS);
  assert_eq!(rain(RenderRainDropsMode::RefractiveDrops, 0.0).count, 60);
  assert_eq!(drops.count, 6000);
  // Length and width in metres, then the least and the most speed in metres a second.
  assert_eq!(streaks.is_refractive, 0);
  assert_eq!(streaks.streak, Vec4::new(5.0, 0.3, 40.0, 80.0));
  assert_eq!(drops.is_refractive, 1);
  assert!(drops.streak.distance(Vec4::new(0.55, 0.1, 24.0, 48.0)) < 1e-4);
  assert_eq!(streaks.axis, drops.axis);
  assert_eq!(streaks.fall, drops.fall);
  assert_eq!(streaks.aim, drops.aim);
  assert_eq!(streaks.pace, drops.pace);
  assert_eq!(streaks.near, drops.near);
}

#[test]
fn falls_the_rain_as_the_extended_engine_leans_scatters_and_slows_it() {
  let rain = |strength: f32, gust: f32| {
    falling_rain(Falling {
      strength,
      gust,
      ..Falling::default()
    })
  };
  let still: RainUniform = rain(0.0, 0.0);

  // From 20 m up over a square with a 15 m side, 5 m ahead of the camera.
  assert_eq!(still.fall.truncate(), Vec3::new(20.0, 30.0, 15.0));
  assert_eq!(still.aim.truncate().truncate(), AIM);
  // Still air falls at half the pace, each drop scattered by 15° and a half more. The full pace starts at two thirds of
  // the strongest wind, which leans the drops by 35° and scatters them by half of 15°.
  assert!(still.axis.truncate().distance(Vec3::NEG_Y) < 1e-6);
  assert!((still.axis.w - 22.5f32.to_radians()).abs() < 1e-6);
  assert_eq!(still.pace, 0.5);
  assert_eq!(rain(0.7, 0.0).pace, 1.0);
  assert!((rain(1.0, 0.0).axis.y + 35f32.to_radians().cos()).abs() < 1e-5);
  assert!((rain(1.0, 0.0).axis.w - 7.5f32.to_radians()).abs() < 1e-6);
  // The rain's own gust leans still air and can cancel the lean of the wind.
  assert!((rain(0.0, 0.5).axis.y + 17.5f32.to_radians().cos()).abs() < 1e-5);
  assert!(rain(0.5, -0.5).axis.truncate().distance(Vec3::NEG_Y) < 1e-6);
}

#[test]
fn leans_the_rain_downwind() {
  let lean: Vec4 = falling_rain(Falling {
    strength: 1.0,
    direction: 90f32.to_radians(),
    ..Falling::default()
  })
  .axis;

  assert!((lean.x - 35f32.to_radians().sin()).abs() < 1e-5);
  assert!(lean.z.abs() < 1e-6);
}

#[test]
fn aims_the_drops_ahead_and_follows_a_turn_over_about_a_second() {
  let ahead: Vec2 = RainFall::ease_aim(None, Vec3::NEG_Z, 0.0);

  assert!(ahead.distance(AIM) < 1e-6);
  assert!(RainFall::ease_aim(None, Vec3::NEG_Y, 0.0).length() < 1e-6);
  assert!(RainFall::ease_aim(Some(ahead), Vec3::Z, 1.0 / 60.0).distance(ahead) < 0.2);
  assert!(RainFall::ease_aim(Some(ahead), Vec3::Z, 1.0).y > 1.0);
}

#[test]
fn rings_the_refractive_drops_tile_on_the_water_and_nothing_for_the_engine_streaks() {
  let water: Vec4 = Vec4::new(0.0, 0.0, 128.0, 50.0);
  let falling = |drops: RenderRainDropsMode| {
    falling_rain(Falling {
      drops,
      ..Falling::default()
    })
  };
  let on_water = |drops: RenderRainDropsMode| RainUniform {
    water,
    ..falling(drops)
  };

  assert_eq!(on_water(RenderRainDropsMode::RefractiveDrops).get_rings(), 15.0);
  // Neither without the level's water map nor for the engine's streaks.
  assert_eq!(falling(RenderRainDropsMode::RefractiveDrops).get_rings(), 0.0);
  assert_eq!(on_water(RenderRainDropsMode::Streaks).get_rings(), 0.0);
}

#[test]
fn falls_the_refractive_drops_over_a_wider_square_thinning_out_past_the_engines() {
  let rain: RainUniform = falling_rain(Falling {
    drops: RenderRainDropsMode::RefractiveDrops,
    ..Falling::default()
  });

  // A narrower square has fewer drops by its area. A wider one adds rings of far cells, so ten times the width takes
  // under seven times the drops. The side is held within 5 and 150 m.
  assert_eq!(rain.squared(15.0).count, 6000);
  assert_eq!(rain.squared(7.5).count, 1500);
  assert_eq!(rain.squared(7.5).near, 7.5);
  // The near cell, then five rings of far cells, from 1,500 drops a cell in the first to 60 in the fifth.
  assert_eq!(
    rain.squared(150.0).count,
    6000 + 6000 + 12_000 + 6000 + 4008 + 3008 + 2400
  );
  assert_eq!(rain.squared(150.0).near_count, 6000);
  assert_eq!(rain.squared(150.0).near, 15.0);
  assert_eq!(rain.squared(500.0).fall.z, 150.0);
  assert_eq!(falling_rain(Falling::default()).squared(30.0).count, 2500);
  // Two centimetres a texel, in whole reduction blocks, and at least one block of the coarsest level.
  assert_eq!(RainRings::get_size(15.0), 752);
  assert_eq!(RainRings::get_size(5.0), 512);
}

// Renderer space negates the engine's `z`, and a map's pattern moves against its offset.
#[test]
fn the_rain_the_foliage_the_puddles_and_the_water_all_follow_the_wind() {
  for degrees in [0.0_f32, 45.0, 90.0, 200.0, 315.0] {
    let wind: RenderWind = RenderWind {
      direction: degrees.to_radians(),
      speed: RENDER_STRONGEST_WIND,
    };
    let downwind: Vec2 = Vec2::new(wind.direction.sin(), wind.direction.cos());
    let rain: Vec4 = falling_rain(Falling {
      strength: 1.0,
      direction: wind.direction,
      ..Falling::default()
    })
    .axis;
    let foliage: FoliageWindValues = FoliageWind::default().advance(
      frame_at(0.1, Some(0.0)),
      &RenderFoliageSettings::default(),
      wind,
      FoliageMotion::Blowing,
      0.0,
    );
    let puddles: Vec2 = WetUniform::get_gust(wind);
    let mut water: WaterFlow = WaterFlow::default();

    water.advance(
      frame_at(0.1, Some(0.0)),
      &RenderRefractiveWaterSettings::default(),
      WaterWeather { wind, rain: 0.0 },
    );

    for (name, blown) in [
      ("rain", Vec2::new(rain.x, -rain.z)),
      ("foliage", foliage.wind.truncate().truncate()),
      ("puddles", Vec2::new(puddles.x, -puddles.y)),
      ("water", -water.gusts.as_vec2()),
    ] {
      assert!(
        blown.normalize().distance(downwind) < 1e-5,
        "{name} blows to {blown} at {degrees} degrees"
      );
    }
  }
}

const AIM: Vec2 = Vec2::new(0.0, -5.0);

struct Falling {
  drops: RenderRainDropsMode,
  density: f32,
  strength: f32,
  direction: f32,
  gust: f32,
}

impl Default for Falling {
  fn default() -> Self {
    Self {
      drops: RenderRainDropsMode::Streaks,
      density: 1.0,
      strength: 0.0,
      direction: 0.0,
      gust: 0.0,
    }
  }
}

fn falling_rain(falling: Falling) -> RainUniform {
  RainUniform::new(RainFrame {
    rain: &RenderRainfall {
      color: Vec3::ONE,
      density: falling.density,
    },
    drops: falling.drops,
    wind: RenderWind {
      direction: falling.direction,
      speed: falling.strength * RENDER_STRONGEST_WIND,
    },
    gust: AmbientGust {
      rain: falling.gust,
      ..AmbientGust::default()
    },
    window: Vec4::ZERO,
    cover_shape: Vec4::ZERO,
    aim: AIM,
    splash_indices: 0,
  })
}

#[test]
fn sways_the_trees_by_the_wind_turning_and_stills_them_without_one() {
  let trees: RenderTreeWind = RenderTreeWind {
    amplitude: 0.01,
    ..Default::default()
  };
  let wind: WindUniform = WindUniform::new(Some(&trees), at(0.0));

  assert!(wind.wind.truncate().distance(Vec3::new(0.0, 0.0, -0.01)) < 1e-7);
  assert!(wind.is_swaying());
  assert!(
    WindUniform::new(Some(&trees), at(2.5))
      .wind
      .truncate()
      .distance(Vec3::new(0.01, 0.0, 0.0))
      < 1e-6
  );
  assert!(!WindUniform::new(None, at(1.0)).is_swaying());
  assert!((wind.get_amplitude() - 0.01).abs() < 1e-7);
}

#[test]
fn redraws_a_shadow_for_the_sway_where_the_lean_shows_once_an_interval() {
  let sway = |amplitude: f32, time: f32| ShadowSway {
    amplitude,
    reach: 20.0,
    time: at(f64::from(time)),
    places: &[],
  };

  // A reach of 20 m at an amplitude of 0.01 leans 0.2 m, visible with texels of 0.1 m and not of 1 m.
  assert!(sway(0.01, 1.0).is_redrawn(20.0, 0.1, at(0.0)));
  assert!(!sway(0.01, 1.0).is_redrawn(20.0, 1.0, at(0.0)));
  assert!(!sway(0.0, 1.0).is_redrawn(20.0, 0.01, at(0.0)));
  assert!(!sway(0.01, 1.0 + ShadowSway::INTERVAL * 0.5).is_redrawn(20.0, 0.1, at(1.0)));
  assert!(sway(0.01, 1.0 + ShadowSway::INTERVAL * 0.95).is_redrawn(20.0, 0.1, at(1.0)));
}

// A saturated wait of zero would keep maps drawn ahead of the clock.
#[test]
fn redraws_a_shadow_drawn_after_the_clock_moved_back() {
  let sway = ShadowSway {
    amplitude: 0.01,
    reach: 20.0,
    time: at(1.0),
    places: &[],
  };
  let ahead: LevelTime = at(600.0);

  assert!(sway.is_redrawn(20.0, 0.1, ahead));
  assert!(!ShadowSway { amplitude: 0.0, ..sway }.is_redrawn(20.0, 0.1, ahead));
}

#[test]
fn carries_the_last_frames_sway_for_the_trees_motion() {
  let trees: RenderTreeWind = RenderTreeWind {
    amplitude: 0.01,
    ..Default::default()
  };
  let first: WindUniform = WindUniform::new(Some(&trees), at(0.0)).following(None);
  let second: WindUniform = WindUniform::new(Some(&trees), at(2.5)).following(Some(&first));

  assert_eq!(first.previous_wind, first.wind);
  assert_eq!(second.previous_wind, first.wind);
  assert_eq!(second.previous_wave, first.wave);
  assert_ne!(second.wind, first.wind);
}
