use std::collections::BTreeMap;

use xrf_game_objects::{ObjectId, StateDigest, StateHasher};
use xrf_math::glam::Vec3;

/// A value a script keeps on an object: the Lua values mods store per object, a table ordered by key so its saves and
/// digests never depend on insertion order.
#[derive(Clone, Debug, PartialEq)]
pub enum ScriptValue {
  Bool(bool),
  /// A Lua number.
  Number(f64),
  String(String),
  /// An object's id (`game_object:id()`).
  Id(ObjectId),
  Vector(Vec3),
  /// A table of values by key.
  Table(BTreeMap<String, Self>),
}

impl StateDigest for ScriptValue {
  fn digest(&self, hasher: &mut StateHasher) {
    match self {
      Self::Bool(value) => {
        hasher.write_tag(0);
        value.digest(hasher);
      }
      Self::Number(value) => {
        hasher.write_tag(1);
        value.digest(hasher);
      }
      Self::String(value) => {
        hasher.write_tag(2);
        value.digest(hasher);
      }
      Self::Id(value) => {
        hasher.write_tag(3);
        value.digest(hasher);
      }
      Self::Vector(value) => {
        hasher.write_tag(4);
        value.digest(hasher);
      }
      Self::Table(value) => {
        hasher.write_tag(5);
        value.digest(hasher);
      }
    }
  }
}
