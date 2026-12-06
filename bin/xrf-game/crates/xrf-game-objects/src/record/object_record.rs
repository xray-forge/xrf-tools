use xrf_math::glam::Vec3;
use xrf_spawn::{AlifeObject, ClsId};

use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;
use crate::id::object_id::ObjectId;
use crate::record::object_switching::ObjectSwitching;

/// Common record of every game object: section, class, engine-space position and graph vertices, story and spawn ids,
/// and switching. Read once from the spawn, keeping packet types at that edge. Per-kind data lives in registry concern
/// tables, and level and holder are registry relations changed only through its methods.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectRecord {
  /// Config section it is built from.
  pub section: String,
  /// Level-given name.
  pub name: String,
  pub class: ClsId,
  pub position: Vec3,
  pub direction: Vec3,
  pub game_vertex: Option<u16>,
  pub level_vertex: Option<u32>,
  pub story_id: Option<u32>,
  /// Spawn entry (`CSE_Abstract::m_tSpawnID`), the key of X-Ray's spawn registry.
  pub spawn_id: u16,
  /// Online and offline switching.
  pub switching: ObjectSwitching,
}

impl StateDigest for ObjectRecord {
  /// Digests the class by config name (`ClsId::get_class_name`), independent of `xrf-spawn`'s class order.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      section,
      name,
      class,
      position,
      direction,
      game_vertex,
      level_vertex,
      story_id,
      spawn_id,
      switching,
    } = self;

    section.digest(hasher);
    name.digest(hasher);
    class.get_class_name().digest(hasher);
    position.digest(hasher);
    direction.digest(hasher);
    game_vertex.digest(hasher);
    level_vertex.digest(hasher);
    story_id.digest(hasher);
    spawn_id.digest(hasher);
    switching.digest(hasher);
  }
}

impl ObjectRecord {
  /// Spawn id of objects created during play, X-Ray's "not from the spawn" (`0xFFFF`).
  pub const NO_SPAWN_ID: u16 = u16::MAX;

  /// Returns X-Ray's name for an object created during play (`CALifeSimulatorBase::spawn_item`): section and slot,
  /// padded to four digits.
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
      game_vertex: placed.map(|placed| placed.game_vertex_id),
      level_vertex: placed.map(|placed| placed.level_vertex_id),
      story_id: placed.and_then(|placed| placed.get_story_id()),
      spawn_id: header.spawn_id,
      switching: ObjectSwitching::of_spawn(object),
    }
  }
}
