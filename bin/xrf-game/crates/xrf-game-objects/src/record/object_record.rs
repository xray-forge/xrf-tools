use xrf_game_graph::GraphVertexId;
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::id::object_id::ObjectId;
use crate::placement::placement::Placement;
use crate::placement::placement_key::PlacementKey;
use crate::placement::story_id::StoryId;
use crate::record::entity_name::EntityName;
use crate::record::object_switching::ObjectSwitching;

/// Common record of every game object, with its position and facing in engine space.
///
/// Data of one kind of object lives in the registry's concern tables. The level and the holder are registry relations.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct ObjectRecord {
  /// Entity it is made from.
  #[state(required)]
  pub entity: EntityName,
  /// Name given by the level, or by [`Self::name_created`] for an object created during play.
  pub name: String,
  pub position: Vec3,
  pub direction: Vec3,
  /// Game graph vertex; `None` off the graph.
  pub game_vertex: Option<GraphVertexId>,
  /// Key of the placement it was made from; `None` for an object created during play.
  pub placement: Option<PlacementKey>,
  /// Name that scripts know it by.
  pub story_id: Option<StoryId>,
  /// Online and offline switching.
  #[state(required)]
  pub switching: ObjectSwitching,
  /// Whether it exists only while its level is played, placed as the level is entered and released as it is left.
  #[state(required)]
  pub is_level_scoped: bool,
}

impl ObjectRecord {
  /// Returns the name of an object created during play: the entity and the slot, padded to four digits
  /// (`CALifeSimulatorBase::spawn_item`).
  pub fn name_created(entity: &EntityName, id: ObjectId) -> String {
    format!("{entity}{:04}", id.get_index())
  }

  /// Creates the record of a placed object.
  pub fn of_placement(placement: &Placement) -> Self {
    Self {
      entity: placement.entity.clone(),
      name: placement.name.clone(),
      position: placement.position,
      direction: placement.direction,
      game_vertex: placement.game_vertex,
      placement: Some(placement.key.clone()),
      story_id: placement.story_id.clone(),
      switching: placement.switching.unwrap_or_default(),
      is_level_scoped: false,
    }
  }
}
