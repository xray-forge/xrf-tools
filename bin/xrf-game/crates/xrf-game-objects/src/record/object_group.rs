use xrf_game_serialization::StateSerialize;

use crate::id::object_id::ObjectId;

/// Squad row (`CSE_ALifeOnlineOfflineGroup`): members, commander first, and the assigned smart terrain
/// (`sim_squad_scripted.smart_id`).
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct ObjectGroup {
  pub members: Vec<ObjectId>,
  pub smart: Option<ObjectId>,
}
