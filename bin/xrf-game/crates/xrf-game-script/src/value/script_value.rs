use std::collections::BTreeMap;

use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// A value a script keeps on an object: the Lua values mods store per object, a table ordered by key so its saves and
/// digests never depend on insertion order.
#[derive(Clone, Debug, PartialEq, Archived)]
pub enum ScriptValue {
  #[archived(tag = 0)]
  Bool(bool),
  /// A Lua number.
  #[archived(tag = 1)]
  Number(f64),
  #[archived(tag = 2)]
  String(String),
  /// An object's id (`game_object:id()`).
  #[archived(tag = 3)]
  Id(ObjectId),
  #[archived(tag = 4)]
  Vector(Vec3),
  /// A table of values by key.
  #[archived(tag = 5)]
  Table(BTreeMap<String, Self>),
}
