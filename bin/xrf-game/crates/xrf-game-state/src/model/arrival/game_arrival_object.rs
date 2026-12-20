use std::sync::Arc;

use xrf_game_objects::ObjectId;
use xrf_spawn::ClsId;

/// One object that comes online where a jump arrives, as the view names what draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameArrivalObject {
  pub id: ObjectId,
  /// The visual it wears.
  pub visual: Arc<str>,
  pub class: ClsId,
  /// Whether it plays motions once online, its skin posed by them rather than standing still.
  pub is_animated: bool,
}
