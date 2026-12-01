use xrf_math::glam::Vec3;
use xrf_spawn::{AlifeObject, ClsId};

use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;
use crate::id::object_id::ObjectId;
use crate::record::object_switching::ObjectSwitching;

/// What every object of the game is, whatever system moves it: its section and class, where it stands in the engine's
/// space and on which graph vertices, its story and spawn ids, and how it switches. The game's own record, read once
/// from the spawn; the spawn's packet types stay at that edge. What only some objects have (a creature's health, an ammo
/// box's rounds) is a concern table of the registry's, never a field here; so are the level it stands on and what holds
/// it, which the registry indexes and changes only through its own methods.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectRecord {
  /// The config section it is built from.
  pub section: String,
  /// The name the level gives it.
  pub name: String,
  pub class: ClsId,
  pub position: Vec3,
  pub direction: Vec3,
  pub game_vertex: Option<u16>,
  pub level_vertex: Option<u32>,
  pub story_id: Option<u32>,
  /// Its entry in the spawn (`CSE_Abstract::m_tSpawnID`), which X-Ray's spawn registry keys spawns by.
  pub spawn_id: u16,
  /// How it goes online and offline.
  pub switching: ObjectSwitching,
}

impl StateDigest for ObjectRecord {
  /// Its class by the name the configs spell it (`ClsId::get_class_name`), which `xrf-spawn` keeps however its classes
  /// are ordered.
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
  /// The spawn id of an object the game creates during play, X-Ray's "not from the spawn" (`0xFFFF`): no spawn entry is
  /// found by it.
  pub const NO_SPAWN_ID: u16 = u16::MAX;

  /// The name X-Ray gives an object created during a game (`CALifeSimulatorBase::spawn_item`'s `name_replace`): its
  /// section and its id's slot, padded to four digits.
  pub fn name_created(section: &str, id: ObjectId) -> String {
    format!("{section}{:04}", id.get_index())
  }

  /// The record of a spawned object.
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
