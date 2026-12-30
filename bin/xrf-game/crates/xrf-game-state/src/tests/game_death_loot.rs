use std::sync::Arc;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::ItemType;
use xrf_game_death::{
  DeathLootConfig, DeathLootPlan, LootCountDefinition, LootCountsDefinition, LootCountsDefinitions,
};
use xrf_game_inventory::{ItemDefinition, ItemDefinitions};
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry, ObjectTrader};
use xrf_math::glam::Vec3;

use crate::difficulty::difficulty_command::DifficultyCommand;
use crate::fixtures::difficulty_fixtures::{DIFFICULTIES, with_difficulties};
use crate::fixtures::fixture_states::{self, LEVEL, record, state, static_data_mut};
use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::game_custom_data::GameCustomData;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;

/// Worn on death.
const RIFLE: &str = "wpn_test";

/// Released on death.
const PDA: &str = "device_pda";

/// Held by the body and also dropped by its community.
const MEDKIT: &str = "medkit";

/// Dropped by the community, 30 rounds a box.
const AMMO: &str = "ammo_test";

/// Of community `stalker`.
const CHARACTER: &str = "sim_stalker_test";

/// Always drops as many medkits and rounds as are counted.
const DROP_MANAGER: &str = "\
[ammo_sections]
ammo_test

[default]
ammo_test = 1
medkit = 1

[stalker]
ammo_test = 1
medkit = 1
";

/// Counts by name of an item each. Two medkits and 45 rounds, and four medkits without ammo as the master's.
const COUNTS: [(&str, [(&str, u16); 2]); 2] = [
  (LootCountsDefinitions::DEFAULT, [(AMMO, 45), (MEDKIT, 2)]),
  ("master", [(AMMO, 0), (MEDKIT, 4)]),
];

struct Body {
  game: GameState,
  body: ObjectId,
  rifle: ObjectId,
  pda: ObjectId,
  medkit: ObjectId,
}

/// Sorted sections of its items, and the rounds of its ammo.
#[derive(Debug, PartialEq)]
struct BodyHeld {
  entities: Vec<String>,
  rounds: u32,
}

impl Body {
  fn new() -> Self {
    let mut game: GameState = state();
    let ammo: ItemDefinition = ItemDefinition {
      box_size: Some(30),
      ..ItemDefinition::new(ItemType::Ammo)
    };
    let file: ConfigFile = ConfigFile::parse("drop_manager.ltx", DROP_MANAGER).expect("the drop config parses");
    let mut issues: ConfigIssues = ConfigIssues::default();

    let configs: &mut GameStaticData = static_data_mut(&mut game);

    configs.items = Arc::new(ItemDefinitions::new(
      [
        (EntityName::new(RIFLE), ItemDefinition::new(ItemType::Firearm)),
        (EntityName::new(PDA), ItemDefinition::new(ItemType::Miscellaneous)),
        (EntityName::new(MEDKIT), ItemDefinition::new(ItemType::Consumable)),
        (EntityName::new(AMMO), ammo),
      ],
      &AttributeRegistry::default(),
    ));
    configs.death_loot = DeathLootConfig::read(&file, &mut issues);
    configs.loot_counts = Arc::new(LootCountsDefinitions::new(COUNTS.map(|(name, counts)| {
      let counts: LootCountsDefinition = LootCountsDefinition {
        counts: counts
          .map(|(item, min)| (String::from(item), LootCountDefinition { min, max: None }))
          .into(),
      };

      (String::from(name), counts)
    })));
    configs.characters = fixture_states::characters(
      &format!(
        "<xml><specific_character id=\"{CHARACTER}\"><class>sim</class><community>stalker</community>\
         </specific_character></xml>"
      ),
      "<xml/>",
    );

    assert!(issues.is_empty(), "{:?}", issues.iter().collect::<Vec<_>>());

    let body: ObjectId = Self::create(&mut game.world.objects, "stalker", None);
    let rifle: ObjectId = Self::create(&mut game.world.objects, RIFLE, Some(body));
    let pda: ObjectId = Self::create(&mut game.world.objects, PDA, Some(body));
    let medkit: ObjectId = Self::create(&mut game.world.objects, MEDKIT, Some(body));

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

  fn create(objects: &mut ObjectRegistry, entity: &str, holder: Option<ObjectId>) -> ObjectId {
    let id: ObjectId = objects
      .create(record(String::from(entity), entity, Vec3::ZERO), Some(*LEVEL))
      .expect("an id");

    if holder.is_some() {
      objects.transfer(id, holder, 0);
    }

    id
  }

  fn held(&self) -> BodyHeld {
    let objects: &ObjectRegistry = &self.game.world.objects;
    let mut entities: Vec<String> = objects
      .get_children(self.body)
      .iter()
      .filter_map(|item| objects.get_records().get(*item))
      .map(|record| record.entity.to_string())
      .collect();
    let rounds: u32 = objects
      .get_children(self.body)
      .iter()
      .filter_map(|item| objects.get_ammo().get(*item))
      .map(|ammo| u32::from(ammo.rounds))
      .sum();

    entities.sort();

    BodyHeld { entities, rounds }
  }
}

#[test]
fn a_dead_stalker_that_loses_its_bag_keeps_the_medkit_in_it_and_loses_the_pda() {
  let mut scene: Body = Body::new();
  let objects: &mut ObjectRegistry = &mut scene.game.world.objects;

  // A second PDA, which a death releases, serves as the bag.
  let bag: ObjectId = Body::create(objects, PDA, Some(scene.body));
  let medkit: ObjectId = Body::create(objects, MEDKIT, Some(bag));
  let pda: ObjectId = Body::create(objects, PDA, Some(bag));

  scene.game.leave_body_loot(scene.body, 7);

  let objects: &ObjectRegistry = &scene.game.world.objects;

  assert_eq!(objects.get_parent(medkit), Some(scene.body));
  assert!([bag, pda].iter().all(|item| objects.get_records().get(*item).is_none()));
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
      entities: vec![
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
fn a_dead_stalker_takes_the_drops_counted_as_the_games_difficulty_names() {
  let mut scene: Body = Body::new();

  scene.game = with_difficulties(scene.game, DIFFICULTIES);
  scene
    .game
    .change_difficulty(DifficultyCommand::SetPreset {
      difficulty: String::from("gameplay"),
      preset: String::from("master"),
    })
    .expect("a preset");
  scene.game.leave_body_loot(scene.body, 7);

  assert_eq!(
    scene.held(),
    BodyHeld {
      entities: vec![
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
fn custom_data_its_entity_names_keeps_a_body_as_it_was_and_drops_nothing() {
  let mut scene: Body = Body::new();
  let before: BodyHeld = scene.held();
  let condition: Option<f32> = scene
    .game
    .world
    .objects
    .get_items()
    .get(scene.rifle)
    .map(|item| item.condition);
  let configs: TextConfigSource = TextConfigSource::new("", &[("misc\\keep.ltx", "[keep_items]\n[dont_spawn_loot]\n")]);
  let entities: GameEntities = GameEntities::new([(
    EntityName::new("stalker"),
    EntityDefinition {
      custom_data: Some(String::from("misc\\keep.ltx")),
      ..EntityDefinition::default()
    },
  )]);

  scene
    .game
    .caches
    .set_custom_data(GameCustomData::new([], &Arc::new(entities), &configs));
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
