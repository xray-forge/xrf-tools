use std::sync::Arc;

use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::Difficulty;
use xrf_game_death::{DeathLootConfig, DeathLootPlan};
use xrf_game_inventory::{ItemDefinition, ItemDefinitions};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectTrader};
use xrf_math::glam::Vec3;
use xrf_spawn::{ClsId, SpawnPlacedObjects};

use crate::fixtures::fixture_states::{self, LEVEL, record, state, static_data_mut};
use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::game_custom_data::GameCustomData;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;

/// A rifle the body holds, worn on death.
const RIFLE: &str = "wpn_test";

/// A PDA the body holds, released on death.
const PDA: &str = "device_pda";

/// Medkits the body holds and its community drops.
const MEDKIT: &str = "medkit";

/// Ammo the community drops, 30 rounds a box.
const AMMO: &str = "ammo_test";

/// Character the body is, of community `stalker`.
const CHARACTER: &str = "sim_stalker_test";

/// A `drop_manager.ltx` whose `stalker` community always drops two medkits and 45 rounds at the stalker's difficulty,
/// and four medkits and no ammo at the master's.
const DROP_MANAGER: &str = "\
[ammo_sections]
ammo_test

[item_count_1]
ammo_test = 45, 45
medkit = 2

[item_count_3]
medkit = 4

[default]
ammo_test = 1
medkit = 1

[stalker]
ammo_test = 1
medkit = 1
";

/// A dead stalker of community `stalker` and its rifle, PDA and medkit.
struct Body {
  game: GameState,
  body: ObjectId,
  rifle: ObjectId,
  pda: ObjectId,
  medkit: ObjectId,
}

/// What a body holds: the sections of its items, sorted, and the rounds of its ammo.
#[derive(Debug, PartialEq)]
struct BodyHeld {
  sections: Vec<String>,
  rounds: u32,
}

impl Body {
  fn new() -> Self {
    let mut game: GameState = state();
    let ammo: ItemDefinition = ItemDefinition {
      box_size: Some(30),
      ..ItemDefinition::new(ClsId::AmmoS)
    };
    let file: ConfigFile = ConfigFile::parse("drop_manager.ltx", DROP_MANAGER).expect("the drop config parses");
    let mut issues: ConfigIssues = ConfigIssues::default();

    let configs: &mut GameStaticData = static_data_mut(&mut game);

    configs.items = Arc::new(ItemDefinitions::new([
      (String::from(RIFLE), ItemDefinition::new(ClsId::WpAk74)),
      (String::from(PDA), ItemDefinition::new(ClsId::DPda)),
      (String::from(MEDKIT), ItemDefinition::new(ClsId::SFood)),
      (String::from(AMMO), ammo),
    ]));
    configs.death_loot = DeathLootConfig::read(&file, &mut issues);
    configs.characters = fixture_states::characters(
      &format!(
        "<xml><specific_character id=\"{CHARACTER}\"><class>sim</class><community>stalker</community>\
         </specific_character></xml>"
      ),
      "<xml/>",
    );

    assert!(issues.is_empty(), "{:?}", issues.iter().collect::<Vec<_>>());

    let body: ObjectId = Self::create(&mut game.world.objects, "stalker", ClsId::AiStlS, None);
    let rifle: ObjectId = Self::create(&mut game.world.objects, RIFLE, ClsId::WpAk74, Some(body));
    let pda: ObjectId = Self::create(&mut game.world.objects, PDA, ClsId::DPda, Some(body));
    let medkit: ObjectId = Self::create(&mut game.world.objects, MEDKIT, ClsId::SFood, Some(body));

    game.world.objects.set_trader(
      body,
      ObjectTrader {
        profile: String::from("sim_stalker"),
        character: Some(String::from(CHARACTER)),
        rank: None,
        reputation: None,
        is_infinite_ammo: false,
      },
    );

    Self {
      game,
      body,
      rifle,
      pda,
      medkit,
    }
  }

  /// Creates an object of `section` and `class` on the test level, held by `holder` when given.
  fn create(objects: &mut ObjectRegistry, section: &str, class: ClsId, holder: Option<ObjectId>) -> ObjectId {
    let id: ObjectId = objects
      .create(
        ObjectRecord {
          section: String::from(section),
          ..record(String::from(section), class, Vec3::ZERO, ObjectRecord::NO_SPAWN_ID)
        },
        Some(LEVEL),
      )
      .expect("an id");

    if holder.is_some() {
      objects.transfer(id, holder, 0);
    }

    id
  }

  /// What the body holds.
  fn held(&self) -> BodyHeld {
    let objects: &ObjectRegistry = &self.game.world.objects;
    let mut sections: Vec<String> = objects
      .get_children(self.body)
      .iter()
      .filter_map(|item| objects.get_records().get(*item))
      .map(|record| record.section.clone())
      .collect();
    let rounds: u32 = objects
      .get_children(self.body)
      .iter()
      .filter_map(|item| objects.get_ammo().get(*item))
      .map(|ammo| u32::from(ammo.rounds))
      .sum();

    sections.sort();

    BodyHeld { sections, rounds }
  }
}

#[test]
fn a_dead_stalker_keeps_its_medkit_wears_its_rifle_loses_its_pda_and_takes_its_communitys_drops() {
  let mut scene: Body = Body::new();

  scene.game.leave_body_loot(scene.body, 7);

  let objects: &ObjectRegistry = &scene.game.world.objects;
  let condition: f32 = objects.get_items().get(scene.rifle).expect("the rifle stays").condition;

  assert!((0.4..=0.8).contains(&condition), "{condition}");
  assert!(objects.get_records().get(scene.pda).is_none());
  assert_eq!(objects.get_parent(scene.medkit), Some(scene.body));
  assert_eq!(
    scene.held(),
    BodyHeld {
      sections: vec![
        String::from(AMMO),
        String::from(AMMO),
        String::from(MEDKIT),
        String::from(MEDKIT),
        String::from(MEDKIT),
        String::from(RIFLE)
      ],
      rounds: 45,
    }
  );
}

#[test]
fn a_dead_stalker_takes_the_drops_counted_at_the_games_difficulty() {
  let mut scene: Body = Body::new();

  scene.game.rules.difficulty = Difficulty::Master;
  scene.game.leave_body_loot(scene.body, 7);

  assert_eq!(
    scene.held(),
    BodyHeld {
      sections: vec![
        String::from(MEDKIT),
        String::from(MEDKIT),
        String::from(MEDKIT),
        String::from(MEDKIT),
        String::from(MEDKIT),
        String::from(RIFLE)
      ],
      rounds: 0,
    },
    "four medkits beside its own and no ammo, as the master's counts give"
  );
}

#[test]
fn the_same_seed_body_and_tick_wear_the_rifle_the_same() {
  let wear = || {
    let mut scene: Body = Body::new();

    scene.game.leave_body_loot(scene.body, 7);

    scene
      .game
      .world
      .objects
      .get_items()
      .get(scene.rifle)
      .map(|item| item.condition)
  };

  assert_eq!(wear(), wear());
}

#[test]
fn custom_data_its_section_names_keeps_a_body_as_it_was_and_drops_nothing() {
  let mut scene: Body = Body::new();
  let before: BodyHeld = scene.held();
  let condition: Option<f32> = scene
    .game
    .world
    .objects
    .get_items()
    .get(scene.rifle)
    .map(|item| item.condition);
  let configs: TextConfigSource = TextConfigSource::new(
    "[stalker]\ncustom_data = misc\\keep.ltx\n",
    &[("misc\\keep.ltx", "[keep_items]\n[dont_spawn_loot]\n")],
  );
  let placed: SpawnPlacedObjects = SpawnPlacedObjects {
    levels: Vec::new(),
    objects: Vec::new(),
    total: 0,
    skipped: Vec::new(),
  };

  scene
    .game
    .caches
    .set_custom_data(GameCustomData::of_spawn(&placed, &configs));
  scene.game.leave_body_loot(scene.body, 7);

  assert_eq!(scene.held(), before);
  assert_eq!(
    scene
      .game
      .world
      .objects
      .get_items()
      .get(scene.rifle)
      .map(|item| item.condition),
    condition
  );
}

#[test]
fn the_death_loot_hook_decides_what_the_body_takes() {
  let mut scene: Body = Body::new();
  let before: BodyHeld = scene.held();

  scene
    .game
    .hooks
    .death
    .loot
    .replace(Arc::new(|_: &ObjectRegistry, _: ObjectId, _: DeathLootPlan| {
      DeathLootPlan::default()
    }));
  scene.game.leave_body_loot(scene.body, 7);

  assert_eq!(scene.held(), before);
  assert!(scene.game.world.objects.get_records().get(scene.pda).is_some());
}
