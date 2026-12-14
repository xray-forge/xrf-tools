use xrf_game_archive::Archived;

use crate::id::object_id::ObjectId;

/// Squad row (`CSE_ALifeOnlineOfflineGroup`): members, commander first, and assigned smart terrain
/// (`sim_squad_scripted.smart_id`), if any.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct ObjectGroup {
  pub members: Vec<ObjectId>,
  pub smart: Option<ObjectId>,
}
