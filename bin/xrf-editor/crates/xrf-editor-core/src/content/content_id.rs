use std::fmt::{Display, Formatter, Result as FormatResult};
use std::str::FromStr;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use xrf_hash::{ContentKey, DigestHex};

/// Content as the store names it: the XXH3-128 of its bytes, so the same bytes put twice are held once. A page names
/// it by its lowercase hexadecimal digits, so content it decoded once under an id is never fetched again under it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type), specta(type = String))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContentId([u8; 16]);

impl ContentId {
  /// The id `bytes` are held under.
  pub fn of(bytes: &[u8]) -> Self {
    Self(ContentKey::of(bytes))
  }
}

impl Display for ContentId {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    DigestHex(&self.0).fmt(formatter)
  }
}

impl FromStr for ContentId {
  type Err = String;

  fn from_str(text: &str) -> Result<Self, Self::Err> {
    let mut digest: [u8; 16] = [0; 16];

    // Checked first, as a digit pair alone would take a sign.
    if text.len() != digest.len() * 2 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
      return Err(format!("'{text}' names no content: an id is 32 hexadecimal digits"));
    }

    for (index, byte) in digest.iter_mut().enumerate() {
      *byte = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).map_err(|error| error.to_string())?;
    }

    Ok(Self(digest))
  }
}

impl Serialize for ContentId {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(self)
  }
}

impl<'de> Deserialize<'de> for ContentId {
  fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
    String::deserialize(deserializer)?.parse().map_err(D::Error::custom)
  }
}
