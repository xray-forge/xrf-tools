use xrf_collections::BTreeMap;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

/// Lua value a script keeps on an object.
///
/// Tables are ordered by key, so saves and digests never depend on insertion order.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub enum ScriptValue {
  #[state(tag = 0)]
  Bool(bool),
  /// Lua number.
  #[state(tag = 1)]
  Number(f64),
  #[state(tag = 2)]
  String(String),
  /// Id of an object (`game_object:id()`).
  #[state(tag = 3)]
  Id(ObjectId),
  #[state(tag = 4)]
  Vector(Vec3),
  /// Table of values by key.
  #[state(tag = 5)]
  Table(BTreeMap<String, Self>),
}
