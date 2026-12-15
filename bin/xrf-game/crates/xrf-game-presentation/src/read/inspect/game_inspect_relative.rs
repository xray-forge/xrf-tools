use serde::Serialize;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::read::game_id_number::GameIdNumber;

/// Object related to the inspected one (parent, child, squad, member or smart terrain): id, name and online state.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectRelative {
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub(crate) id: ObjectId,
  pub(crate) name: String,
  pub(crate) is_online: bool,
}

impl GameInspectRelative {
  /// Finds object `id` in `objects`; `None` when there is no such object.
  pub(crate) fn find(objects: &ObjectRegistry, id: ObjectId) -> Option<Self> {
    Some(Self {
      id,
      name: objects.get_records().get(id)?.name.clone(),
      is_online: objects.is_online(id),
    })
  }

  /// Returns the list line: id and name, marked when online.
  pub(crate) fn describe(&self) -> String {
    let online: &str = if self.is_online { ", online" } else { "" };

    format!("{} {}{online}", self.id, self.name)
  }
}
