use std::sync::Arc;

use xrf_game_objects::ObjectId;
use xrf_spawn::ClsId;

/// Object that comes online at a jump's arrival, with the data that draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameArrivalObject {
  pub id: ObjectId,
  /// Visual of the object.
  pub visual: Arc<str>,
  pub class: ClsId,
  /// Whether the object plays motions once online, so its skin is animated.
  pub is_animated: bool,
}
