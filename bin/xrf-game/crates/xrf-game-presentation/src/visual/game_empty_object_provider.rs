use std::time::Instant;

use xrf_world::{WorldObjectFrame, WorldObjectProvider, WorldObjectRead};

/// The objects of a level preloaded and not entered: none, as the simulation places nothing on a level until its loop
/// enters it. Answered at once, so the level's scene does not wait on its objects to stand loaded.
pub(crate) struct GameEmptyObjectProvider;

impl GameEmptyObjectProvider {
  /// The one revision it answers.
  const REVISION: u64 = 0;
}

impl WorldObjectProvider for GameEmptyObjectProvider {
  fn read(&self, _now: Instant, known: Option<u64>, _frame: &mut WorldObjectFrame) -> WorldObjectRead {
    match known {
      Some(Self::REVISION) => WorldObjectRead::Unchanged,
      _ => WorldObjectRead::Changed {
        revision: Self::REVISION,
      },
    }
  }
}
