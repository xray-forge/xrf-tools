use std::sync::Arc;

use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_renderer::RenderSpawnGroup;
use xrf_world::WorldObjectMobility;

/// Online object's visual: its model, posing cycle, display group, mobility, and whether it walks.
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
  /// Whether it plays the cycles the loop chooses for it, a creature whose section walks; false for one standing in
  /// `pose`.
  pub is_walked: bool,
}
