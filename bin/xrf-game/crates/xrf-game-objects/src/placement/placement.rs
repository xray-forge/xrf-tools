use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_math::glam::Vec3;

use crate::placement::placement_key::PlacementKey;
use crate::placement::story_id::StoryId;
use crate::record::entity_name::EntityName;
use crate::record::object_switching::ObjectSwitching;

/// Object placed in a level, by a new game or when the level is entered, with its position and facing in engine space.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
  pub key: PlacementKey,
  /// Level it stands on.
  pub level: LevelId,
  /// Name that scripts know the object by.
  pub story_id: Option<StoryId>,
  /// Entity the object is made from.
  pub entity: EntityName,
  /// Name of its own, without the level.
  pub name: String,
  pub position: Vec3,
  /// Angles about the axes, in radians.
  pub direction: Vec3,
  /// Game graph vertex; `None` on a level without any.
  pub game_vertex: Option<GraphVertexId>,
  /// Online and offline switching in place of its entity's; `None` keeps that.
  pub switching: Option<ObjectSwitching>,
  /// Text of its own config; `None` for an object without any.
  pub custom_data: Option<String>,
}
