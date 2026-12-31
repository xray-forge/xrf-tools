//! Projectiles in flight as the world shows them: their trails, and the way from the weapon that launched them.

use std::sync::Arc;
use std::time::Duration;

use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_game_ballistics::{ProjectileDefinition, ProjectileDefinitions};
use xrf_game_contract::fixtures::reference_fixtures::refer_to_all;
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_state::{GameFlight, GameFrame};
use xrf_math::glam::{Mat4, Vec3};
use xrf_sound_definition::SoundDefinitions;
use xrf_visual::LightSource;
use xrf_world::{
  WorldEffectKey, WorldHostAnchor, WorldHostLaunch, WorldHostLight, WorldHostSustainedEffect, WorldHostSustainedSound,
  WorldObjectFrame, WorldObjectKey, WorldObjectModel, WorldSoundKind, WorldSoundSettings,
};

use crate::tests::game_player_hud::{drawn, player_hud};
use crate::visual::game_effect_group::GameEffectGroup;
use crate::visual::game_flights::GameFlights;
use crate::visual::game_player_hud::GamePlayerHud;

const PROJECTILES: &str = "\
[projectile.rocket]
visual = weapons\\rocket.ogf
radius = 0.05
trail.sound = rocket_flight
fuse.on_contact = true
engine.time = 3
engine.acceleration = 40
engine.trail.particles = smoke
engine.trail.particles_offset = 1
engine.trail.light.color = 0.6, 0.5, 0.3
engine.trail.light.range = 15

[projectile.bolt]
radius = 0.05
fuse.time = 1
";

const SOUNDS: &str = "\
[sound.rocket_flight]
files = sounds\\fly_1.ogg, sounds\\fly_2.ogg
min_distance = 5
max_distance = 90
volume = 0.5
noise_distance = 0
layers.far.files = sounds\\far.ogg
layers.far.max_distance = 300
";

const ROCKET: u32 = 5;

fn layer(path: &str, text: &str) -> DefinitionLayer {
  DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from(path),
      bytes: text.as_bytes().to_vec(),
    }],
  }
}

fn flights() -> GameFlights {
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let sounds: SoundDefinitions = SoundDefinitions::read(&[layer("sounds.ltx", SOUNDS)], &mut issues);

  assert!(issues.is_empty(), "{issues:?}");

  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<ProjectileDefinition>(),
    &[layer("projectiles.ltx", PROJECTILES)],
  )
  .with_others(sounds.get_names().clone());
  let projectiles: ProjectileDefinitions = ProjectileDefinitions::read(&mut loader, &refer_to_all(PROJECTILES));
  let issues: DefinitionIssues = loader.finish();

  assert!(issues.is_empty(), "{issues:?}");

  GameFlights::new(Arc::new(projectiles), Arc::new(sounds))
}

fn flight(is_burning: bool) -> GameFlight {
  GameFlight {
    id: ObjectId::of_index(ROCKET),
    entity: EntityName::new("rocket"),
    weapon: Some(ObjectId::of_index(7)),
    thrown: 100,
    is_burning,
    velocity: Vec3::new(1.0, 2.0, 30.0),
  }
}

fn show(flight: GameFlight) -> WorldObjectFrame {
  let mut frame: WorldObjectFrame = WorldObjectFrame::default();
  let latest: GameFrame = GameFrame {
    flights: vec![flight],
    ..drawn(0, false)
  };

  flights().append_trails(&latest, &mut frame);

  frame
}

fn object() -> WorldObjectKey {
  WorldObjectKey::new(ObjectId::of_index(ROCKET).get_raw())
}

fn key(group: GameEffectGroup, index: u32) -> WorldEffectKey {
  group.get_key(object().get_raw(), index)
}

#[test]
fn a_burning_rocket_leaves_particles_behind_it_and_gives_its_light() {
  let frame: WorldObjectFrame = show(flight(true));
  let [
    WorldHostSustainedEffect {
      key: effect_key,
      anchor: WorldHostAnchor::Object {
        object: followed,
        offset,
      },
      particles,
      velocity,
    },
  ] = &frame.sustained_effects[..]
  else {
    panic!("one trail, not {:?}", frame.sustained_effects);
  };

  assert_eq!(*effect_key, key(GameEffectGroup::Engine, 0));
  assert_eq!((*followed, &**particles), (object(), "smoke"));
  assert_eq!(*velocity, Vec3::new(1.0, 2.0, -30.0), "in renderer space");
  // An object of renderer space points along its -Z.
  assert!(
    offset.transform_point3(Vec3::ZERO).abs_diff_eq(Vec3::Z, 1e-6),
    "{offset}"
  );
  assert!(
    offset.transform_vector3(Vec3::NEG_Z).abs_diff_eq(Vec3::Z, 1e-6),
    "{offset}"
  );
  assert_eq!(
    frame.lights,
    [WorldHostLight {
      key: key(GameEffectGroup::Engine, 0),
      anchor: WorldHostAnchor::Object {
        object: object(),
        offset: Mat4::IDENTITY,
      },
      source: LightSource::Projectile,
      color: Vec3::new(0.6, 0.5, 0.3),
      range: 15.0,
      is_shadowed: true,
    }]
  );
}

#[test]
fn a_burnt_out_rocket_keeps_only_the_sound_of_its_flight_one_recording_of_each_layer() {
  let frame: WorldObjectFrame = show(flight(false));
  let sound = |index: u32, file: &str, max_distance: f32| WorldHostSustainedSound {
    key: key(GameEffectGroup::Flight, index),
    anchor: WorldHostAnchor::Object {
      object: object(),
      offset: Mat4::IDENTITY,
    },
    reference: Arc::from(file),
    kind: WorldSoundKind::Projectile,
    velocity: Vec3::new(1.0, 2.0, -30.0),
    settings: Some(WorldSoundSettings {
      min_distance: 5.0,
      max_distance,
      base_volume: 0.5,
      is_occluded: true,
    }),
  };

  assert_eq!(frame.sustained_effects, []);
  assert_eq!(frame.lights, []);
  assert_eq!(
    frame.sustained_sounds,
    [sound(0, "sounds\\fly_2.ogg", 90.0), sound(1, "sounds\\far.ogg", 300.0),]
  );
}

#[test]
fn a_projectile_of_no_trail_takes_nothing_with_it() {
  let frame: WorldObjectFrame = show(GameFlight {
    entity: EntityName::new("bolt"),
    ..flight(false)
  });

  assert!(frame.sustained_effects.is_empty() && frame.sustained_sounds.is_empty() && frame.lights.is_empty());
}

#[test]
fn a_launched_projectile_is_drawn_from_the_fire_point_of_the_weapon_in_hand_for_a_short_time() {
  let hud: GamePlayerHud = player_hud();
  let launch = |flight: GameFlight, age: f32| -> Option<WorldHostLaunch> {
    let mut launches: Vec<WorldHostLaunch> = Vec::new();
    let latest: GameFrame = GameFrame {
      flights: vec![flight],
      ..drawn(0, false)
    };

    GameFlights::append_launches(
      &latest,
      &hud,
      |thrown| {
        assert_eq!(thrown, 100);

        Duration::from_secs_f32(age)
      },
      &mut launches,
    );

    launches.pop()
  };
  let left: WorldHostLaunch = launch(flight(true), 0.0).expect("a launch");

  assert_eq!((left.object, left.share), (object(), 1.0));
  assert_eq!(left.from.object, WorldObjectKey::new(u64::MAX));
  assert_eq!(left.from.offset, Vec3::new(0.0, 0.042, -0.684));

  let shares: Vec<f32> = [0.05, 0.15, 0.3]
    .map(|age| launch(flight(true), age).expect("a launch").share)
    .to_vec();

  assert!(shares.is_sorted_by(|a, b| a > b) && shares[2] > 0.0, "{shares:?}");
  assert_eq!(launch(flight(true), 0.4), None);

  for weapon in [None, Some(ObjectId::of_index(8))] {
    assert_eq!(
      launch(GameFlight { weapon, ..flight(true) }, 0.0),
      None,
      "{weapon:?} is not in hand"
    );
  }
}

#[test]
fn keeps_the_models_that_projectiles_fly_as_loaded() {
  let mut models: Vec<WorldObjectModel> = Vec::new();

  flights().append_resident_models(&mut models);

  assert_eq!(
    models,
    [WorldObjectModel {
      visual: Arc::from("weapons\\rocket"),
      pose: None,
      is_animated: false,
    }]
  );
}
