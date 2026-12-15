use std::sync::Arc;

use xrf_game_config::ConfigFile;
use xrf_game_objects::ObjectRecord;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_states::{record, state};
use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::game_custom_data::GameCustomData;
use crate::spawn::spawned_custom_data::SpawnedCustomData;
use crate::state::game_state::GameState;

/// Two sections sharing a custom data file, one naming a file that is missing and one naming none.
const SYSTEM: &str = "\
[stalker]
custom_data = misc\\default_custom_data.ltx

[stalker_quiet]:stalker

[stalker_lost]
custom_data = misc\\missing.ltx

[stalker_plain]
";

/// Spawn id of the spawn object whose text keeps its items.
const KEEPING: u16 = 7;

/// Spawn id of the spawn object whose text does not parse, naming a section twice.
const BROKEN: u16 = 8;

/// Reads `SYSTEM`'s sections and the custom data of two spawn objects of section `stalker`: [`KEEPING`], whose text
/// keeps its items, and [`BROKEN`], whose text does not parse, naming a section twice.
fn read() -> GameCustomData {
  let configs: TextConfigSource =
    TextConfigSource::new(SYSTEM, &[("misc\\default_custom_data.ltx", "[dont_spawn_loot]")]);
  let spawned: [SpawnedCustomData; 2] = [
    SpawnedCustomData {
      spawn_id: KEEPING,
      name: String::from("keeping"),
      text: String::from("[keep_items]\n"),
    },
    SpawnedCustomData {
      spawn_id: BROKEN,
      name: String::from("broken"),
      text: String::from("[twice]\n[twice]\n"),
    },
  ];

  GameCustomData::new(spawned, &configs)
}

/// A created object of `section`.
fn created(section: &str) -> ObjectRecord {
  ObjectRecord {
    section: String::from(section),
    ..record(
      String::from(section),
      ClsId::AiStlS,
      Vec3::ZERO,
      ObjectRecord::NO_SPAWN_ID,
    )
  }
}

/// The spawn object of section `stalker` carrying `spawn_id`.
fn spawned(spawn_id: u16) -> ObjectRecord {
  record(String::from("spawned"), ClsId::AiStlS, Vec3::ZERO, spawn_id)
}

#[test]
fn a_created_object_takes_the_file_its_section_names_inherited_or_not_read_once_at_the_start() {
  let mut custom_data: GameCustomData = read();

  for section in ["stalker", "stalker_quiet"] {
    assert!(
      custom_data
        .get(&created(section))
        .is_some_and(|file| file.has_section("dont_spawn_loot")),
      "{section}"
    );
  }

  assert!(custom_data.get(&created("stalker_plain")).is_none());
  assert!(custom_data.get(&created("stalker_lost")).is_none());
  assert_eq!(custom_data.count_parsed(), 0, "a created object parses nothing");
  assert_eq!(custom_data.find_section_path("stalker_lost"), Some("misc\\missing.ltx"));
  assert!(
    custom_data
      .find_file("misc\\missing.ltx")
      .is_some_and(|read| read.is_err()),
    "a file that does not read is kept as its error"
  );
}

#[test]
fn two_creatures_of_one_section_share_its_file_and_a_spawn_objects_text_is_parsed_once() {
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

  let keeping: ObjectRecord = spawned(KEEPING);
  let reads: Vec<Arc<ConfigFile>> = (0..2)
    .map(|_| game.caches.get_custom_data(&keeping).expect("the packet's text"))
    .collect();

  assert!(
    reads[0].has_section("keep_items"),
    "a spawn object takes its packet's text over its section's file"
  );
  assert!(Arc::ptr_eq(&reads[0], &reads[1]), "the text is parsed once and shared");
  assert_eq!(game.caches.custom_data_mut().count_parsed(), 1);
}

#[test]
fn text_that_does_not_parse_is_parsed_once_and_kept_as_not_parsing() {
  let mut custom_data: GameCustomData = read();
  let broken: ObjectRecord = spawned(BROKEN);

  assert!(
    custom_data.get(&broken).is_none(),
    "text that does not parse gives nothing, not its section's file"
  );
  assert!(custom_data.get_spawned(BROKEN).is_some_and(|parsed| parsed.is_err()));
  assert!(custom_data.get(&broken).is_none());
  assert_eq!(custom_data.count_parsed(), 1);
}

#[test]
fn cleared_custom_data_forgets_the_texts_parsed_and_parses_them_again_alike() {
  let mut custom_data: GameCustomData = read();
  let keeping: ObjectRecord = spawned(KEEPING);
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
