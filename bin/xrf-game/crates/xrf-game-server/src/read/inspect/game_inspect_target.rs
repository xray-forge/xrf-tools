use xrf_game_objects::ObjectId;

/// Object to inspect: by id, or by registry slot at any generation, as a pick in the view names it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameInspectTarget {
  Id(ObjectId),
  Slot(u32),
}
