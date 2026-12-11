use std::fmt::{Display, Formatter, Result as FmtResult};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use xrf_chunk::ContentHash;
use xrf_error::{XrfError, XrfResult};

/// The SHA-256 of a file's bytes, which records name its content by, in lowercase hex.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct FileDigest([u8; 32]);

impl FileDigest {
  pub fn of(bytes: &[u8]) -> Self {
    Self(ContentHash::of(bytes))
  }
}

impl Display for FileDigest {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    self.0.iter().try_for_each(|byte| write!(formatter, "{byte:02x}"))
  }
}

impl FromStr for FileDigest {
  type Err = XrfError;

  fn from_str(text: &str) -> XrfResult<Self> {
    let digest = || -> Option<[u8; 32]> {
      let mut digest: [u8; 32] = [0; 32];

      if text.len() != digest.len() * 2 || !text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
      }

      for (byte, pair) in digest.iter_mut().zip(text.as_bytes().as_chunks::<2>().0) {
        *byte = u8::from_str_radix(str::from_utf8(pair).ok()?, 16).ok()?;
      }

      Some(digest)
    };

    digest()
      .map(Self)
      .ok_or_else(|| XrfError::invalid(format!("'{text}' is not a SHA-256 in lowercase hex")))
  }
}

impl TryFrom<String> for FileDigest {
  type Error = XrfError;

  fn try_from(text: String) -> XrfResult<Self> {
    text.parse()
  }
}

impl From<FileDigest> for String {
  fn from(digest: FileDigest) -> Self {
    digest.to_string()
  }
}
