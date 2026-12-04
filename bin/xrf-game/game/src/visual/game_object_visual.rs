use std::sync::Arc;

use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_renderer::RenderSpawnGroup;
use xrf_world::WorldObjectMobility;

use crate::visual::game_creature_gait::GameCreatureGait;

/// Online object's visual: its model, posing cycle, display group, mobility, and gait when it walks.
#[derive(Clone, Debug, PartialEq)]
pub struct GameObjectVisual {
  pub id: ObjectId,
  /// Visual, one `Arc` shared per visual.
  pub visual: Arc<str>,
  /// Cycle whose first frame poses it, a creature's class idle; `None` for the visual's own `idle`, as with props. One
  /// `Arc` per cycle.
  pub pose: Option<Arc<str>>,
  /// Level viewer spawn group; `None` for creatures.
  pub group: Option<RenderSpawnGroup>,
  /// Display offset from the record's place in engine space: a squad member's ring place, else zero.
  pub offset: Vec3,
  /// `Movable` for a creature, which may walk, for its whole life; `Static` for anything else.
  pub mobility: WorldObjectMobility,
  /// How it is animated as it moves, a creature's whose section walks; `None` for one standing in `pose`.
  pub gait: Option<GameCreatureGait>,
}
