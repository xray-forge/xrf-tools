use xray_spawn::{AlifeObject, ClsId, SpawnId};
use xrf_game_graph::GraphVertexId;
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::id::object_id::ObjectId;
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
  /// Node of the level's AI map it last stood on; `None` until its level finds the ground under it.
  pub level_vertex: Option<u32>,
  pub story_id: Option<u32>,
  /// Id of the spawn entry (`CSE_Abstract::m_tSpawnID`), the key of X-Ray's spawn registry;
  /// [`SpawnId::NONE`] for an object created during play.
  pub spawn_id: SpawnId,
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

  /// Creates the record of a spawned object.
  pub fn of_spawn(object: &AlifeObject) -> Self {
    let header = &object.header;
    let placed = object.inherited.get_abstract();

    Self {
      section: header.section.clone(),
      name: header.name.clone(),
      class: object.clsid.clone(),
      position: Vec3::new(header.position.x, header.position.y, header.position.z),
      direction: Vec3::new(header.direction.x, header.direction.y, header.direction.z),
      game_vertex: placed
        .and_then(|placed| placed.get_game_vertex_id())
        .map(|id| GraphVertexId::of_index(id.0)),
      level_vertex: None,
      story_id: placed.and_then(|placed| placed.get_story_id()),
      spawn_id: header.spawn_id,
      switching: ObjectSwitching::of_spawn(object),
    }
  }
}
