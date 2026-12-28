use xray_spawn::{AlifeObject, GameVertexId, SpawnId};

use crate::fixtures::new_artefact;
use crate::spawn::LevelSpawnObjectDetails;

// A built spawn leaves `header.id` unassigned in nearly every object.
#[test]
fn shows_the_id_that_tells_the_object_apart_in_its_spawn() {
  let mut object: AlifeObject = new_artefact("artefact", "af_medusa");

  assert_eq!(object.header.id, u16::MAX);
  object.header.spawn_id = SpawnId(13376);

  assert_eq!(LevelSpawnObjectDetails::of(&object).spawn_id, SpawnId(13376));
}

#[test]
fn shows_no_game_vertex_for_an_object_a_spawn_build_has_not_placed() {
  let mut object: AlifeObject = new_artefact("artefact", "af_medusa");

  assert_eq!(
    LevelSpawnObjectDetails::of(&object).game_vertex_id,
    Some(GameVertexId(0))
  );
  object
    .inherited
    .get_abstract_mut()
    .expect("an abstract part")
    .game_vertex_id = GameVertexId::NONE;

  assert_eq!(LevelSpawnObjectDetails::of(&object).game_vertex_id, None);
}
