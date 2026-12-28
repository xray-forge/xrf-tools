use xray_spawn::ClsId;
use xrf_game_graph::GraphVertexId;
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::id::object_id::ObjectId;
use crate::placement::placement::Placement;
use crate::placement::placement_key::PlacementKey;
use crate::placement::story_id::StoryId;
use crate::record::object_switching::ObjectSwitching;

/// Common record of every game object, with its position and facing in engine space.
///
/// Data of one kind of object lives in the registry's concern tables. The level and the holder are registry relations.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct ObjectRecord {
  /// Config section the object is built from.
  pub section: String,
  /// Name given by the level, or by [`Self::name_created`] for an object created during play.
  pub name: String,
  #[state(required)]
  pub class: ClsId,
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
}

impl ObjectRecord {
  /// Returns the name of an object created during play: the section and the slot, padded to four digits
  /// (`CALifeSimulatorBase::spawn_item`).
  pub fn name_created(section: &str, id: ObjectId) -> String {
    format!("{section}{:04}", id.get_index())
  }

  /// Creates the record of a placed object.
  pub fn of_placement(placement: &Placement) -> Self {
    let object = &placement.object;
    let header = &object.header;

    Self {
      section: header.section.clone(),
      name: header.name.clone(),
      class: object.clsid.clone(),
      position: Vec3::new(header.position.x, header.position.y, header.position.z),
      direction: Vec3::new(header.direction.x, header.direction.y, header.direction.z),
      game_vertex: object
        .inherited
        .get_abstract()
        .and_then(|placed| placed.get_game_vertex_id())
        .map(|id| GraphVertexId::of_index(id.0)),
      placement: Some(placement.key.clone()),
      story_id: placement.story_id.clone(),
      switching: ObjectSwitching::of_spawn(object),
    }
  }
}
