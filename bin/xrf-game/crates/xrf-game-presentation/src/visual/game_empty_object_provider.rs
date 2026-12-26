use std::time::Instant;

use xrf_world::{WorldObjectFrame, WorldObjectProvider, WorldObjectRead};

/// Object provider of a preloaded level, which has no objects until the loop enters it.
///
/// It answers at once, so the level's scene does not wait for objects.
pub(crate) struct GameEmptyObjectProvider;

impl GameEmptyObjectProvider {
  /// Only revision it reports.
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
