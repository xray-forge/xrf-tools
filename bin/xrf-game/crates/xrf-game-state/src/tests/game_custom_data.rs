use xrf_game_objects::ObjectRecord;
use xrf_math::glam::Vec3;
use xrf_spawn::{ClsId, SpawnPlacedObjects};

use crate::fixtures::fixture_states::record;
use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::game_custom_data::GameCustomData;

/// Two sections sharing a custom data file, one naming a file that is missing and one naming none.
const SYSTEM: &str = "\
[stalker]
custom_data = misc\\default_custom_data.ltx

[stalker_quiet]:stalker

[stalker_lost]
custom_data = misc\\missing.ltx

[stalker_plain]
";

/// Reads the custom data of no spawn objects and `SYSTEM`'s sections.
fn read() -> GameCustomData {
  let configs: TextConfigSource =
    TextConfigSource::new(SYSTEM, &[("misc\\default_custom_data.ltx", "[dont_spawn_loot]")]);
  let placed: SpawnPlacedObjects = SpawnPlacedObjects {
    levels: Vec::new(),
    objects: Vec::new(),
    total: 0,
    skipped: Vec::new(),
  };

  GameCustomData::of_spawn(&placed, &configs)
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

#[test]
fn a_created_object_takes_the_file_its_section_names_inherited_or_not_read_once_at_the_start() {
  let custom_data: GameCustomData = read();

  for section in ["stalker", "stalker_quiet"] {
    assert!(
      custom_data
        .read(&created(section))
        .is_some_and(|file| file.has_section("dont_spawn_loot")),
      "{section}"
    );
  }

  assert!(custom_data.read(&created("stalker_plain")).is_none());
  assert!(custom_data.read(&created("stalker_lost")).is_none());
  assert_eq!(custom_data.find_section_path("stalker_lost"), Some("misc\\missing.ltx"));
  assert!(
    custom_data
      .find_file("misc\\missing.ltx")
      .is_some_and(|read| read.is_err()),
    "a file that does not read is kept as its error"
  );
}
