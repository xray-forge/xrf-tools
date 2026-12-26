use std::fmt::{self, Display, Formatter};

use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};
use xrf_hash::Fnv1a;

use crate::description::game_description::GameDescription;

/// Hash of a game's description, by which a bridge finds out whether the game it drives has the interfaces it listed.
///
/// It is the 64-bit FNV-1a of the description's canonical JSON: compact, with every object's keys sorted, so it is
/// stable across builds and platforms. It is written as sixteen hexadecimal digits, since not every reader keeps a JSON
/// number above 2^53 exact. The game's `ready` event and attach file carry it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GameDescriptionDigest(u64);

impl GameDescriptionDigest {
  /// Number of hexadecimal digits in the written digest.
  const DIGITS: usize = 16;

  /// Computes the digest of `description`.
  ///
  /// # Panics
  ///
  /// Never: a description is plain data with string keys, which always serializes as JSON.
  pub fn of(description: &GameDescription) -> Self {
    let value: Value = serde_json::to_value(description).expect("a description writes as JSON");
    let canonical: Vec<u8> = serde_json::to_vec(&Self::sort_keys(value)).expect("a JSON value writes");

    Self(Fnv1a::of(&canonical))
  }

  /// Returns the digest as a number.
  pub fn get_value(self) -> u64 {
    self.0
  }

  /// Parses the digest from `text`, in the form [`Display`] writes.
  ///
  /// # Errors
  ///
  /// Returns an error for text that is not sixteen hexadecimal digits.
  pub fn parse(text: &str) -> Result<Self, String> {
    if text.len() != Self::DIGITS || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
      return Err(format!(
        "'{text}' is no description digest: it is {} hexadecimal digits",
        Self::DIGITS
      ));
    }

    u64::from_str_radix(text, 16)
      .map(Self)
      .map_err(|error| error.to_string())
  }

  /// Returns `value` with every object's keys sorted, whatever order the JSON map keeps them in.
  fn sort_keys(value: Value) -> Value {
    match value {
      Value::Object(object) => {
        let mut entries: Vec<(String, Value)> = object.into_iter().collect();

        entries.sort_by(|left, right| left.0.cmp(&right.0));

        Value::Object(
          entries
            .into_iter()
            .map(|(key, value)| (key, Self::sort_keys(value)))
            .collect::<Map<String, Value>>(),
        )
      }
      Value::Array(items) => Value::Array(items.into_iter().map(Self::sort_keys).collect()),
      other => other,
    }
  }
}

impl Display for GameDescriptionDigest {
  /// Formats the digest as sixteen hexadecimal digits.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{:016x}", self.0)
  }
}

impl Serialize for GameDescriptionDigest {
  /// Writes the digest as its sixteen hexadecimal digits.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(self)
  }
}

impl<'de> Deserialize<'de> for GameDescriptionDigest {
  /// Reads the digest from its sixteen hexadecimal digits (`parse`).
  fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
    Self::parse(&String::deserialize(deserializer)?).map_err(D::Error::custom)
  }
}
