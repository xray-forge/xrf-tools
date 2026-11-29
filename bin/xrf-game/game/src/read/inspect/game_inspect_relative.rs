use serde::Serialize;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::read::game_id_number::GameIdNumber;

/// An object named beside the one inspected, as what holds it, what it holds, its squad, a member or its smart terrain:
/// its id, its name and whether it is online.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectRelative {
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub id: ObjectId,
  pub name: String,
  pub is_online: bool,
}

impl GameInspectRelative {
  /// Object `id` as `objects` holds it, none where it holds no such object.
  pub(crate) fn find(objects: &ObjectRegistry, id: ObjectId) -> Option<Self> {
    Some(Self {
      id,
      name: objects.get_records().get(id)?.name.clone(),
      is_online: objects.is_online(id),
    })
  }

  /// The line it is listed as: its id and name, marked where it is online.
  pub(crate) fn describe(&self) -> String {
    let online: &str = if self.is_online { ", online" } else { "" };

    format!("{} {}{online}", self.id, self.name)
  }
}
