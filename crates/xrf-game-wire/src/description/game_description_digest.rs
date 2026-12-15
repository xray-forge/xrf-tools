use std::fmt::{self, Display, Formatter};

use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::description::game_description::GameDescription;

/// Hash of a game's description, so a bridge tells by one number whether the game it drives describes the interfaces
/// it listed: 64-bit FNV-1a over the description's canonical JSON, compact with every object's keys in order, stable
/// across builds and platforms. A test pins the digest of a fixed description. It is written as its sixteen hexadecimal
/// digits, as the game's `ready` event and attach file carry it, since a JSON number past 2^53 does not read back
/// whole everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GameDescriptionDigest(u64);

impl GameDescriptionDigest {
  /// FNV-1a's 64-bit offset basis.
  const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

  /// FNV-1a's 64-bit prime.
  const PRIME: u64 = 0x0000_0100_0000_01b3;

  /// Hexadecimal digits the digest is written in.
  const DIGITS: usize = 16;

  /// Computes the digest of `description`.
  ///
  /// # Panics
  ///
  /// Never: a description is plain data with string keys, which always writes as JSON.
  pub fn of(description: &GameDescription) -> Self {
    let value: Value = serde_json::to_value(description).expect("a description writes as JSON");
    let canonical: Vec<u8> = serde_json::to_vec(&Self::sort_keys(value)).expect("a JSON value writes");

    Self(canonical.iter().fold(Self::OFFSET_BASIS, |hash, byte| {
      (hash ^ u64::from(*byte)).wrapping_mul(Self::PRIME)
    }))
  }

  /// The digest as a number.
  pub fn get_value(self) -> u64 {
    self.0
  }

  /// The digest `text` writes, as [`Display`] writes it.
  ///
  /// # Errors
  ///
  /// Refuses text that is not sixteen hexadecimal digits.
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

  /// `value` with every object's keys in order, whichever order the JSON map keeps them in.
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
