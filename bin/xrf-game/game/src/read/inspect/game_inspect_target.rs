use xrf_game_objects::ObjectId;

/// Inspector target: an object by id, or whichever object is in a registry slot now, as view picks name objects by the
/// slot the object provider drew them under.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameInspectTarget {
  Id(ObjectId),
  Slot(u32),
}
