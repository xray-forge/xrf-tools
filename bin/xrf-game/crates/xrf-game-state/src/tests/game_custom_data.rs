use std::sync::Arc;

use xrf_game_config::ConfigFile;
use xrf_game_loop::LoopState;
use xrf_game_objects::{
  EntityName, ObjectId, ObjectRecord, ObjectRegistry, Placement, PlacementKey, Placements, StoryId,
};
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_states::{LEVEL, record, state};
use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::game_custom_data::GameCustomData;
use crate::spawn::placed_custom_data::PlacedCustomData;
use crate::state::game_state::GameState;

/// Files and story ids of the entities by entity: two share a file, one names a missing file and one names none.
const ENTITIES: &[(&str, Option<&str>, Option<&str>)] = &[
  ("stalker", Some("misc\\default_custom_data.ltx"), None),
  ("stalker_quiet", Some("misc\\default_custom_data.ltx"), None),
  ("stalker_lost", Some("misc\\missing.ltx"), None),
  ("stalker_plain", None, None),
  ("noah", Some("misc\\noah.ltx"), Some("noah_of_the_section")),
  ("noah_guard", Some("misc\\default_custom_data.ltx"), Some("noah_guard")),
  (
    "noah_guard_quiet",
    Some("misc\\default_custom_data.ltx"),
    Some("noah_guard"),
  ),
];

/// Files that [`ENTITIES`] name.
const FILES: &[(&str, &str)] = &[
  ("misc\\default_custom_data.ltx", "[dont_spawn_loot]"),
  ("misc\\noah.ltx", "[story_object]\nstory_id = noah_of_the_file\n"),
];

/// Name of the object whose custom data keeps its items.
const KEEPING: &str = "keeping";

/// Name of the object whose custom data does not parse, because it names an entity twice.
const BROKEN: &str = "broken";

fn key(name: &str) -> PlacementKey {
  PlacementKey::new(Some("shore"), name).expect("a key")
}

fn read() -> GameCustomData {
  let configs: TextConfigSource = TextConfigSource::new("", FILES);
  let entities: GameEntities = GameEntities::new(ENTITIES.iter().map(|(entity, custom_data, story_id)| {
    (
      EntityName::new(entity),
      EntityDefinition {
        custom_data: custom_data.map(String::from),
        story_id: story_id.map(String::from),
        ..EntityDefinition::default()
      },
    )
  }));
  let placed = [(KEEPING, "[keep_items]\n"), (BROKEN, "[twice]\n[twice]\n")].map(|(name, text)| {
    (
      key(name),
      PlacedCustomData {
        name: String::from(name),
        text: String::from(text),
      },
    )
  });

  GameCustomData::new(placed, &Arc::new(entities), &configs)
}

fn created(entity: &str) -> ObjectRecord {
  ObjectRecord {
    entity: EntityName::new(entity),
    ..record(String::from(entity), "stalker", Vec3::ZERO)
  }
}

fn placed(name: &str) -> ObjectRecord {
  ObjectRecord {
    placement: Some(key(name)),
    ..record(String::from(name), "stalker", Vec3::ZERO)
  }
}

#[test]
fn a_created_object_takes_the_file_its_entity_names_read_once_at_the_start() {
  let mut custom_data: GameCustomData = read();

  for entity in ["stalker", "stalker_quiet"] {
    assert!(
      custom_data
        .get(&created(entity))
        .is_some_and(|file| file.has_section("dont_spawn_loot")),
      "{entity}"
    );
  }

  assert!(custom_data.get(&created("stalker_plain")).is_none());
  assert!(custom_data.get(&created("stalker_lost")).is_none());
  assert_eq!(custom_data.count_parsed(), 0, "a created object parses nothing");
  assert_eq!(
    custom_data.find_entity_path(&EntityName::new("stalker_lost")),
    Some("misc\\missing.ltx")
  );
  assert!(
    custom_data
      .find_file("misc\\missing.ltx")
      .is_some_and(|read| read.is_err()),
    "a file that does not read is kept as its error"
  );
}

#[test]
fn objects_take_the_story_id_of_their_entitys_file_else_of_the_entity_one_object_each() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let own_text: ObjectRecord = ObjectRecord {
    entity: EntityName::new("noah"),
    ..placed(KEEPING)
  };
  let named: ObjectRecord = ObjectRecord {
    story_id: Some(StoryId::new("placed_with_one")),
    ..created("noah_guard")
  };
  let ids: Vec<ObjectId> = [
    created("noah"),
    own_text,
    named,
    created("noah_guard"),
    created("noah_guard_quiet"),
    created("stalker_plain"),
  ]
  .into_iter()
  .map(|record| objects.create(record, None).expect("a free id"))
  .collect();

  assert_eq!(read().give_story_ids(&mut objects, &ids), 3);

  let story_ids: Vec<Option<&str>> = objects
    .get_records()
    .iter()
    .map(|(_, record)| record.story_id.as_ref().map(StoryId::as_str))
    .collect();

  assert_eq!(
    story_ids,
    [
      Some("noah_of_the_file"),
      Some("noah_of_the_section"),
      Some("placed_with_one"),
      Some("noah_guard"),
      None,
      None
    ],
    "a placed object's own text replaces the file, and an inherited name is taken already"
  );
}

#[test]
fn an_object_created_in_play_is_named_by_the_end_of_its_step() {
  let mut game: GameState = state();

  game.caches.set_custom_data(read());

  let guard: ObjectId = game
    .world
    .objects
    .create(created("noah_guard"), None)
    .expect("a free id");

  game.apply_deferred();

  assert_eq!(game.world.objects.find_by_story_id("noah_guard"), Some(guard));
}

#[test]
fn two_creatures_of_one_section_share_its_file_and_a_placed_objects_text_is_parsed_once() {
  let mut game: GameState = state();

  game.caches.set_custom_data(read());

  let first: Arc<ConfigFile> = game
    .caches
    .get_custom_data(&created("stalker"))
    .expect("the section's file");
  let second: Arc<ConfigFile> = game
    .caches
    .get_custom_data(&created("stalker_quiet"))
    .expect("the section's file");

  assert!(Arc::ptr_eq(&first, &second), "the file is read once and shared");

  let keeping: ObjectRecord = placed(KEEPING);
  let reads: Vec<Arc<ConfigFile>> = (0..2)
    .map(|_| game.caches.get_custom_data(&keeping).expect("its own text"))
    .collect();

  assert!(
    reads[0].has_section("keep_items"),
    "a placed object takes its own text over its section's file"
  );
  assert!(Arc::ptr_eq(&reads[0], &reads[1]), "the text is parsed once and shared");
  assert_eq!(game.caches.custom_data_mut().count_parsed(), 1);
}

#[test]
fn the_custom_data_of_a_level_goes_with_it_and_that_of_the_world_stays() {
  let mut custom_data: GameCustomData = read();
  let enter = |text: &str| {
    let mut placements: Placements = Placements::default();

    let _ = placements.add(Placement {
      key: key("gate"),
      name: String::from("gate"),
      custom_data: Some(String::from(text)),
      level: *LEVEL,
      position: Vec3::ZERO,
      direction: Vec3::ZERO,
      entity: EntityName::new("stalker"),
      game_vertex: None,
      story_id: None,
      switching: None,
    });
    placements
  };
  let has_section = |custom_data: &mut GameCustomData, section: &str| {
    custom_data
      .get_placed(&key("gate"))
      .is_some_and(|read| read.expect("it parses").has_section(section))
  };

  custom_data.enter_level(&enter("[first]\n"));
  assert!(has_section(&mut custom_data, "first"));

  custom_data.enter_level(&enter("[second]\n"));
  assert!(has_section(&mut custom_data, "second"), "not the text parsed before");

  custom_data.enter_level(&Placements::default());
  assert!(custom_data.get_placed(&key("gate")).is_none());
  assert!(custom_data.get_placed(&key(KEEPING)).is_some());
}

#[test]
fn text_that_does_not_parse_is_parsed_once_and_kept_as_not_parsing() {
  let mut custom_data: GameCustomData = read();
  let broken: ObjectRecord = placed(BROKEN);

  assert!(
    custom_data.get(&broken).is_none(),
    "text that does not parse gives nothing, not its section's file"
  );
  assert!(
    custom_data
      .get_placed(&key(BROKEN))
      .is_some_and(|parsed| parsed.is_err())
  );
  assert!(custom_data.get(&broken).is_none());
  assert_eq!(custom_data.count_parsed(), 1);
}

#[test]
fn cleared_custom_data_forgets_the_texts_parsed_and_parses_them_again_alike() {
  let mut custom_data: GameCustomData = read();
  let keeping: ObjectRecord = placed(KEEPING);
  let before: Option<Arc<ConfigFile>> = custom_data.get(&keeping);

  custom_data.clear();

  assert_eq!(custom_data.count_parsed(), 0);

  let after: Option<Arc<ConfigFile>> = custom_data.get(&keeping);

  assert!(after.is_some_and(|file| file.has_section("keep_items")));
  assert!(before.is_some());
  assert!(
    custom_data.get(&created("stalker")).is_some(),
    "the section files are kept"
  );
}
