use serde::Serialize;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// First objects of a list of children or squad members, in registry order, with the total count.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub(crate) struct GameInspectRelatives {
  pub(crate) listed: Vec<GameInspectRelative>,
  pub(crate) count: usize,
}

impl GameInspectRelatives {
  /// Finds the first `listed` of `ids` in `objects` and counts all `ids`.
  pub(crate) fn find(objects: &ObjectRegistry, ids: &[ObjectId], listed: usize) -> Self {
    Self {
      listed: ids
        .iter()
        .take(listed)
        .filter_map(|id| GameInspectRelative::find(objects, *id))
        .collect(),
      count: ids.len(),
    }
  }

  /// Describes the list: `title` with the count, one indented line per object, then the number not listed.
  pub(crate) fn describe(&self, title: &str) -> Vec<String> {
    let more: usize = self.count.saturating_sub(self.listed.len());

    std::iter::once(format!("{title} {}:", self.count))
      .chain(self.listed.iter().map(|relative| format!("  {}", relative.describe())))
      .chain((more > 0).then(|| format!("  and {more} more")))
      .collect()
  }
}
