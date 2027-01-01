//! Ambient effects of the weather: the ambient picked, and when effects start, stop and leave.

use std::time::Duration;

use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderParticleStats, RenderParticleStep, RenderParticles};

use crate::contract::weather::world_ambient_effect_report::WorldAmbientEffectReport;
use crate::contract::weather::world_ambient_report::WorldAmbientReport;
use crate::host::world_ambient::WorldAmbient;
use crate::host::world_ambient_effect::WorldAmbientEffect;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::level::ambient::ambient_frame::AmbientFrame;
use crate::level::ambient::level_ambient_effects::LevelAmbientEffects;
use crate::level::particles::particle_simulation::ParticleSimulation;
use crate::tests::level::particles::fixtures::{simulate, still};
use crate::weather::weather_ambients::WeatherAmbients;

const OUTDOORS: Vec3 = Vec3::new(10.0, 2.0, -5.0);

fn weather(effects: &[&str]) -> WorldLevelWeather {
  WorldLevelWeather {
    ambients: HashMap::from([(
      String::from("day"),
      WorldAmbient {
        effects: effects.iter().map(|it| String::from(*it)).collect(),
        least_period: Duration::from_secs(10),
        most_period: Duration::from_secs(20),
        ..WorldAmbient::default()
      },
    )]),
    ambient_effects: effects
      .iter()
      .map(|name| {
        (
          String::from(*name),
          WorldAmbientEffect {
            particles: format!("nature\\{name}"),
            life_time: Duration::from_secs(1),
            offset: [0.0, 5.0, 0.0],
            ..WorldAmbientEffect::default()
          },
        )
      })
      .collect(),
    ..WorldLevelWeather::default()
  }
}

fn day() -> WeatherAmbients {
  WeatherAmbients {
    names: [Some(String::from("day")), Some(String::from("day"))],
    weight: 0.3,
  }
}

struct AmbientScene {
  simulation: ParticleSimulation,
  effects: LevelAmbientEffects,
  now: Duration,
  playing: u32,
}

impl AmbientScene {
  fn new(engine: XrayEngine, particles: &[&str]) -> Self {
    Self {
      simulation: simulate(engine, particles.iter().map(|name| still(name)).collect()),
      effects: LevelAmbientEffects::default(),
      now: Duration::ZERO,
      playing: 0,
    }
  }

  fn update(&mut self, frame: AmbientFrame<'_>, outdoors: Option<Vec3>, now: u64) {
    self.now = Duration::from_millis(now);
    self
      .effects
      .update(&mut self.simulation, Some(frame), outdoors, self.now);
    self.step();
  }

  fn restart(&mut self) {
    self.effects.restart(Some(&mut self.simulation));
    self.step();
  }

  fn step(&mut self) {
    let stats: RenderParticleStats = self.simulation.simulate(
      &RenderParticleStep {
        time: self.now,
        eye: OUTDOORS,
        frustums: &[],
        is_parallel: false,
      },
      &mut RenderParticles::default(),
    );

    self.playing = stats.effects;
  }

  fn get_started(&self) -> Option<WorldAmbientEffectReport> {
    self
      .effects
      .report(self.now)
      .effect
      .filter(|effect| self.playing > 0 && !effect.remaining.is_zero())
  }
}

fn list_starts(engine: XrayEngine, names: &[&str], span: u64) -> Vec<(u64, String)> {
  let particles: Vec<String> = names.iter().map(|name| format!("nature\\{name}")).collect();
  let mut scene: AmbientScene = AmbientScene::new(engine, &particles.iter().map(String::as_str).collect::<Vec<_>>());
  let (weather, ambients) = (weather(names), day());
  let frame: AmbientFrame<'_> = AmbientFrame {
    ambients: &ambients,
    level: &weather,
  };
  let mut starts: Vec<(u64, String)> = Vec::new();
  let mut was_playing: bool = false;

  for now in (1..span).step_by(50) {
    scene.update(frame, Some(OUTDOORS), now);

    let started: Option<WorldAmbientEffectReport> = scene.get_started();
    let is_playing: bool = started.is_some();

    if let Some(started) = started
      && !was_playing
    {
      starts.push((now, started.particles));
    }

    was_playing = is_playing;
  }

  starts
}

#[test]
fn a_frame_plays_the_first_keyframes_ambient_while_the_chance_falls_short_of_the_way_left() {
  let ambients: WeatherAmbients = WeatherAmbients {
    names: [Some(String::from("dawn")), Some(String::from("day"))],
    weight: 0.25,
  };

  assert_eq!(ambients.pick(0.0), Some("dawn"));
  assert_eq!(ambients.pick(0.74), Some("dawn"));
  assert_eq!(ambients.pick(0.75), Some("day"));
  assert!(!ambients.is_settled());
}

#[test]
fn an_effect_starts_at_once_outdoors_then_waits_its_ambients_period() {
  let starts: Vec<(u64, String)> = list_starts(XrayEngine::Vanilla, &["fog"], 60_000);

  assert_eq!(starts[0], (1, String::from("nature\\fog")));
  assert!(starts.len() >= 3, "{starts:?}");

  for pair in starts.windows(2) {
    let wait: u64 = pair[1].0 - pair[0].0;

    assert!((10_000..=20_050).contains(&wait), "{starts:?}");
  }
}

#[test]
fn the_same_level_plays_the_same_effects_at_the_same_moments() {
  let names: [&str; 3] = ["fog", "leaves", "vortex"];

  assert_eq!(
    list_starts(XrayEngine::Extended, &names, 120_000),
    list_starts(XrayEngine::Extended, &names, 120_000)
  );
}

#[test]
fn an_effect_stops_once_its_life_is_up_and_goes_once_it_has_died() {
  let mut scene: AmbientScene = AmbientScene::new(XrayEngine::Vanilla, &["nature\\fog"]);
  let (weather, ambients) = (weather(&["fog"]), day());
  let frame: AmbientFrame<'_> = AmbientFrame {
    ambients: &ambients,
    level: &weather,
  };

  scene.update(frame, Some(OUTDOORS), 1);
  scene.update(frame, Some(OUTDOORS), 900);
  assert!(scene.get_started().is_some());

  scene.update(frame, Some(OUTDOORS), 1_001);
  assert!(scene.get_started().is_none());

  scene.update(frame, Some(OUTDOORS), 1_100);
  assert_eq!(scene.playing, 0);
  assert!(scene.effects.report(scene.now).effect.is_none(), "its emitter left");
}

#[test]
fn indoors_no_effect_starts_and_one_playing_stops() {
  let mut scene: AmbientScene = AmbientScene::new(XrayEngine::Vanilla, &["nature\\fog"]);
  let (weather, ambients) = (weather(&["fog"]), day());
  let frame: AmbientFrame<'_> = AmbientFrame {
    ambients: &ambients,
    level: &weather,
  };

  scene.update(frame, None, 1);
  assert_eq!(scene.playing, 0);

  let mut going_in: AmbientScene = AmbientScene::new(XrayEngine::Vanilla, &["nature\\fog"]);

  going_in.update(frame, Some(OUTDOORS), 1);
  going_in.update(frame, None, 100);
  assert!(going_in.get_started().is_none());
}

#[test]
fn an_ambient_without_effects_plays_none() {
  let mut scene: AmbientScene = AmbientScene::new(XrayEngine::Vanilla, &[]);
  let (weather, ambients) = (weather(&[]), day());

  scene.update(
    AmbientFrame {
      ambients: &ambients,
      level: &weather,
    },
    Some(OUTDOORS),
    1,
  );
  assert_eq!(scene.playing, 0);
}

#[test]
fn playing_one_now_ends_the_one_playing_and_starts_without_waiting() {
  let mut scene: AmbientScene = AmbientScene::new(XrayEngine::Vanilla, &["nature\\fog", "nature\\leaves"]);
  let (weather, ambients) = (weather(&["fog", "leaves"]), day());
  let frame: AmbientFrame<'_> = AmbientFrame {
    ambients: &ambients,
    level: &weather,
  };

  scene.update(frame, Some(OUTDOORS), 1);

  let first: WorldAmbientReport = scene.effects.report(Duration::from_millis(500));

  assert!(
    first
      .effect
      .as_ref()
      .is_some_and(|it| it.remaining == Duration::from_millis(501))
  );
  assert!(first.wait >= Duration::from_millis(9_500));

  scene.effects.play_now();
  scene.update(frame, Some(OUTDOORS), 600);

  let second: WorldAmbientReport = scene.effects.report(Duration::from_millis(600));

  assert!(
    second
      .effect
      .as_ref()
      .is_some_and(|it| it.remaining == Duration::from_secs(1))
  );
  assert!(second.wait >= Duration::from_secs(10));
  assert_eq!(second.played, first.played + 1);

  // Indoors the effect ends and none starts.
  scene.effects.play_now();
  scene.update(frame, None, 700);
  assert_eq!(scene.playing, 0);
}

// A sequence's first frame restarts the effects, so the first one plays again with its first seed.
#[test]
fn a_restart_ends_what_plays_and_plays_on_as_from_the_first_frame() {
  let names: [&str; 3] = ["fog", "leaves", "vortex"];
  let particles: Vec<String> = names.iter().map(|name| format!("nature\\{name}")).collect();
  let mut scene: AmbientScene = AmbientScene::new(
    XrayEngine::Extended,
    &particles.iter().map(String::as_str).collect::<Vec<_>>(),
  );
  let (weather, ambients) = (weather(&names), day());
  let frame: AmbientFrame<'_> = AmbientFrame {
    ambients: &ambients,
    level: &weather,
  };

  scene.update(frame, Some(OUTDOORS), 1);

  let first: WorldAmbientEffectReport = scene.get_started().expect("an effect plays at once");

  for now in (51..45_000).step_by(50) {
    scene.update(frame, Some(OUTDOORS), now);
  }

  assert!(
    scene.effects.report(Duration::from_secs(45)).played > 1,
    "effects played on"
  );

  scene.restart();

  assert_eq!(scene.playing, 0, "what played left the scene");

  scene.update(frame, Some(OUTDOORS), 45_001);

  assert_eq!(scene.get_started(), Some(first));
  assert_eq!(
    scene.effects.report(scene.now).played,
    1,
    "it draws the first seed again"
  );
}
