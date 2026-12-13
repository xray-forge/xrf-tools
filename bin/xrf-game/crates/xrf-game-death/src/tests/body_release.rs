//! Keeps the corpses lying at once under a cap: the farthest that lay long enough beyond the player's reach go, and a
//! body with a story id or a kept item never does.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, TeleportCause};
use xrf_ltx::{Ltx, LtxResolution};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::loot::death_loot_config::DeathLootConfig;
use crate::release::body_release::BodyRelease;
use crate::release::body_release_config::BodyReleaseConfig;
use crate::release::body_release_scene::BodyReleaseScene;
use crate::release::corpses::Corpses;
use crate::tests::fixtures::{config, create};

/// A tick of 10 ms, so a minute is 6,000 ticks.
const STEP: Duration = Duration::from_millis(10);

/// Dead stalkers at 50, 100 and 200 m from the player at the origin, registered at tick 0 under a cap of 2.
struct Field {
  objects: ObjectRegistry,
  corpses: Corpses,
  bodies: [ObjectId; 3],
  config: BodyReleaseConfig,
}

impl Field {
  fn new() -> Self {
    let mut objects: ObjectRegistry = ObjectRegistry::default();
    let mut corpses: Corpses = Corpses::default();
    let bodies: [ObjectId; 3] = [50.0, 100.0, 200.0].map(|distance| Self::dead_at(&mut objects, distance));

    for body in bodies {
      assert!(corpses.register(body, 0));
    }

    Self {
      objects,
      corpses,
      bodies,
      config: BodyReleaseConfig {
        max_bodies: 2,
        ..BodyReleaseConfig::default()
      },
    }
  }

  /// Creates a dead stalker `distance` metres along +Z.
  fn dead_at(objects: &mut ObjectRegistry, distance: f32) -> ObjectId {
    let body: ObjectId = create(objects, ("stalker", ClsId::AiStlS), None);
    let place: ObjectPlace = objects.get_place(body).expect("the body stands somewhere");

    objects.teleport_to(
      body,
      ObjectPlace {
        position: Vec3::Z * distance,
        ..place
      },
      TeleportCause::Pose,
    );
    objects.set_creature(body, ObjectCreature { health: 0.0 });

    body
  }

  /// Picks the bodies to release at `tick`, those `kept` names refused by the scene.
  fn pick(&mut self, tick: u64, kept: &[ObjectId]) -> Vec<ObjectId> {
    let can_release = |body: ObjectId| !kept.contains(&body);
    let scene: BodyReleaseScene<'_> = BodyReleaseScene {
      objects: &self.objects,
      config: &self.config,
      player: Vec3::ZERO,
      tick,
      step: STEP,
      can_release: &can_release,
    };

    BodyRelease::pick(&mut self.corpses, &scene)
  }
}

#[test]
fn releases_the_farthest_corpse_over_the_cap_once_it_lay_a_minute() {
  let mut field: Field = Field::new();

  assert!(field.pick(5_999, &[]).is_empty(), "none lay a minute yet");
  assert_eq!(field.corpses.len(), 3);
  assert_eq!(field.pick(6_000, &[]), [field.bodies[2]]);
  assert_eq!(field.corpses.len(), 2);
  assert!(field.pick(6_000, &[]).is_empty(), "the cap holds");
}

#[test]
fn passes_a_body_the_scene_keeps_and_none_within_reach_of_the_player() {
  let mut field: Field = Field::new();

  assert_eq!(field.pick(6_000, &[field.bodies[2]]), [field.bodies[1]]);

  let mut near: Field = Field::new();

  near.config.min_distance = 150.0;
  assert_eq!(
    near.pick(6_000, &[near.bodies[2]]),
    [],
    "the 50 and 100 m bodies lie within 150 m"
  );
}

#[test]
fn forgets_bodies_that_are_no_longer_creatures_and_passes_the_living() {
  let mut field: Field = Field::new();
  let box_id: ObjectId = create(&mut field.objects, ("box", ClsId::SInvBox), None);

  field.corpses.register(box_id, 0);
  field
    .objects
    .set_creature(field.bodies[2], ObjectCreature { health: 1.0 });

  assert_eq!(field.pick(6_000, &[]), [field.bodies[1]]);
  assert!(!field.corpses.contains(box_id));
  assert!(field.corpses.contains(field.bodies[2]), "the living stays registered");
}

#[test]
fn keeps_a_body_with_a_story_id_or_a_kept_item() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let loot: DeathLootConfig = config();
  let plain: ObjectId = create(&mut objects, ("stalker", ClsId::AiStlS), None);
  let holding: ObjectId = create(&mut objects, ("stalker", ClsId::AiStlS), None);
  let story: ObjectId = objects
    .create(
      ObjectRecord {
        story_id: Some(7),
        ..objects.get_records().get(plain).expect("the plain body").clone()
      },
      Some(0),
    )
    .expect("the story body is created");

  create(&mut objects, ("medkit", ClsId::SFood), Some(plain));
  create(&mut objects, ("device_pda_quest", ClsId::DPda), Some(holding));

  assert!(BodyRelease::can_release(&objects, &loot, plain));
  assert!(!BodyRelease::can_release(&objects, &loot, holding));
  assert!(!BodyRelease::can_release(&objects, &loot, story));
}

#[test]
fn registers_a_body_once_keeping_its_first_tick() {
  let mut corpses: Corpses = Corpses::default();
  let body: ObjectId = ObjectId::of_index(4);

  assert!(corpses.register(body, 10));
  assert!(!corpses.register(body, 20));
  assert_eq!(corpses.get_list()[0].died, 10);
  assert!(corpses.remove(body) && corpses.is_empty());
}

#[test]
fn reads_the_config_keeping_defaults_for_missing_and_mistyped_keys() {
  let read = |text: &str| -> (BodyReleaseConfig, usize) {
    let ltx: Ltx = Ltx::read_from_str(text).expect("the config parses");
    let file: ConfigFile =
      ConfigFile::of_resolution("release_body_manager.ltx", Arc::new(LtxResolution::new_plain(ltx)));
    let mut issues: ConfigIssues = ConfigIssues::default();
    let config: BodyReleaseConfig = BodyReleaseConfig::read(&file, &mut issues);

    (config, issues.iter().count())
  };

  assert_eq!(
    read("[config]\nmin_distance = 40\nidle_after_death = 30000\nmax_body_count = 8\n"),
    (
      BodyReleaseConfig {
        min_distance: 40.0,
        idle_after_death: Duration::from_secs(30),
        max_bodies: 8,
      },
      0
    )
  );
  assert_eq!(
    read("[config]\nmax_body_count = many\n"),
    (BodyReleaseConfig::default(), 1)
  );
  assert_eq!(read("[other]\n"), (BodyReleaseConfig::default(), 0));
}
