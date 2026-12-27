use xrf_spawn::{AlifeObject, SpawnId};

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
