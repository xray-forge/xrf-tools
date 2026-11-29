use serde::Serialize;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// Objects named beside the one inspected, as what it holds or a squad's members: the first few, in the registry's
/// order, and how many there are, so a read copies a bounded list however many an object holds.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub(crate) struct GameInspectRelatives {
  pub listed: Vec<GameInspectRelative>,
  pub count: usize,
}

impl GameInspectRelatives {
  /// The first `listed` of `ids` as `objects` holds them, and how many `ids` there are.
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

  /// `title` with how many there are, then a line each, indented, and how many more there are than listed.
  pub(crate) fn describe(&self, title: &str) -> Vec<String> {
    let more: usize = self.count.saturating_sub(self.listed.len());

    std::iter::once(format!("{title} {}:", self.count))
      .chain(self.listed.iter().map(|relative| format!("  {}", relative.describe())))
      .chain((more > 0).then(|| format!("  and {more} more")))
      .collect()
  }
}
