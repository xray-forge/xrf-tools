use xray_spawn::{AlifeObject, ClsId};
use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_math::glam::Vec3;

use crate::placement::placement_key::PlacementKey;
use crate::placement::story_id::StoryId;
use crate::record::object_switching::ObjectSwitching;

/// Object that the world places in a new game, with its position and facing in engine space.
#[derive(Clone, Debug, PartialEq)]
pub struct Placement {
  pub key: PlacementKey,
  /// Level it stands on; `None` off the graph.
  pub level: Option<LevelId>,
  /// Name that scripts know the object by.
  pub story_id: Option<StoryId>,
  /// Placement of the object that holds it.
  pub holder: Option<PlacementKey>,
  /// Config section the object is built from.
  pub section: String,
  /// Name given by the level, as written there.
  pub name: String,
  pub class: ClsId,
  pub position: Vec3,
  /// Angles about the axes, in radians.
  pub direction: Vec3,
  /// Game graph vertex; `None` off the graph.
  pub game_vertex: Option<GraphVertexId>,
  /// Online and offline switching.
  pub switching: ObjectSwitching,
  /// Text of its own config; `None` for a class without any.
  pub custom_data: Option<String>,
  /// Packet of X-Ray's spawn, for what only some classes have.
  pub object: AlifeObject,
}
