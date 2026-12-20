use xrf_level_source::{LevelSectionsPart, LevelSpawnPart};
use xrf_session::{SessionPart, SessionPartId};
use xrf_world::WorldLevelRead;

use crate::render::LevelRenderSource;
use crate::render::level_input_build::LevelInputBuild;

/// Names the parts whose builds a load of `read` waits for.
fn list_built_for(read: WorldLevelRead) -> Vec<&'static str> {
  LevelInputBuild::list_for(LevelRenderSource::list_dependencies(read))
    .into_iter()
    .map(|build| build.part.get_name())
    .collect()
}

// A pooled part a load reached with no build ahead of it would be built inside the load, where another load reading
// it waits for that build inside the pool.
#[test]
fn builds_ahead_every_pooled_part_a_read_reaches() {
  for read in WorldLevelRead::ALL {
    for part in SessionPartId::list_transitive(LevelRenderSource::list_dependencies(read)) {
      assert!(
        !part.is_pooled() || LevelInputBuild::find(part).is_some(),
        "the {} read reaches the pooled part '{}', which nothing builds ahead",
        read.get_name(),
        part.get_name()
      );
    }
  }
}

#[test]
fn waits_for_the_pooled_parts_a_read_names_and_those_its_unpooled_parts_read() {
  // The lights part, built by its reader, reads the spawn; the spawned visuals are built by their reader.
  assert_eq!(
    list_built_for(WorldLevelRead::Lights),
    [LevelSectionsPart::NAME, LevelSpawnPart::NAME]
  );
  assert_eq!(list_built_for(WorldLevelRead::Models), Vec::<&str>::new());
}
