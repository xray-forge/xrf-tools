use xrf_collections::BTreeMap;
use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// Lua value a script keeps on an object.
///
/// Tables are ordered by key, so saves and digests never depend on insertion order.
#[derive(Clone, Debug, PartialEq, Archived)]
pub enum ScriptValue {
  #[archived(tag = 0)]
  Bool(bool),
  /// Lua number.
  #[archived(tag = 1)]
  Number(f64),
  #[archived(tag = 2)]
  String(String),
  /// Id of an object (`game_object:id()`).
  #[archived(tag = 3)]
  Id(ObjectId),
  #[archived(tag = 4)]
  Vector(Vec3),
  /// Table of values by key.
  #[archived(tag = 5)]
  Table(BTreeMap<String, Self>),
}
