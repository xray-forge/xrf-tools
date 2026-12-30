//! Release of the farthest corpses over the limit.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_graph::LevelId;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, StoryId, TeleportCause};
use xrf_ltx::{Ltx, LtxResolution};
use xrf_math::glam::Vec3;

use crate::loot::death_loot_config::DeathLootConfig;
use crate::release::body_release::BodyRelease;
use crate::release::body_release_config::BodyReleaseConfig;
use crate::release::body_release_scene::BodyReleaseScene;
use crate::release::corpses::Corpses;
use crate::tests::fixtures::{config, create};

/// One minute is 6,000 ticks of this length.
const STEP: Duration = Duration::from_millis(10);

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

  fn dead_at(objects: &mut ObjectRegistry, distance: f32) -> ObjectId {
    let body: ObjectId = create(objects, "stalker", None);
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
  let box_id: ObjectId = create(&mut field.objects, "box", None);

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
  let plain: ObjectId = create(&mut objects, "stalker", None);
  let holding: ObjectId = create(&mut objects, "stalker", None);
  let packed: ObjectId = create(&mut objects, "stalker", None);
  let story: ObjectId = objects
    .create(
      ObjectRecord {
        story_id: Some(StoryId::new("quest_body")),
        ..objects.get_records().get(plain).expect("the plain body").clone()
      },
      Some(LevelId::new(0, "shore")),
    )
    .expect("the story body is created");

  create(&mut objects, "medkit", Some(plain));
  create(&mut objects, "device_pda_quest", Some(holding));

  let bag: ObjectId = create(&mut objects, "backpack", Some(packed));

  create(&mut objects, "device_pda_quest", Some(bag));

  assert!(BodyRelease::can_release(&objects, &loot, plain));
  assert!(!BodyRelease::can_release(&objects, &loot, holding));
  assert!(
    !BodyRelease::can_release(&objects, &loot, packed),
    "one in a bag counts"
  );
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
