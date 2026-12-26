use std::fmt::Write;

use hyper::header::HeaderValue;

/// Secret every request of this launch carries, so no other program can read through the transport.
#[derive(Clone, Debug)]
pub(crate) struct TransportToken {
  /// Token as sent, in hexadecimal.
  value: String,
}

impl TransportToken {
  /// Number of random bytes in a token.
  const LENGTH: usize = 32;

  const SCHEME: &'static [u8] = b"Bearer ";

  /// Generates a random token.
  pub(crate) fn generate() -> Result<Self, getrandom::Error> {
    let mut bytes: [u8; Self::LENGTH] = [0; Self::LENGTH];

    getrandom::fill(&mut bytes)?;

    Ok(Self {
      value: bytes
        .iter()
        .fold(String::with_capacity(Self::LENGTH * 2), |mut value, byte| {
          // Writing to a string cannot fail.
          let _ = write!(value, "{byte:02x}");

          value
        }),
    })
  }

  pub(crate) fn get_value(&self) -> &str {
    &self.value
  }

  /// Returns whether an `Authorization` header carries this token, comparing in constant time.
  pub(crate) fn is_authorizing(&self, header: Option<&HeaderValue>) -> bool {
    header
      .and_then(|value| value.as_bytes().strip_prefix(Self::SCHEME))
      .is_some_and(|presented| Self::is_same(presented, self.value.as_bytes()))
  }

  fn is_same(left: &[u8], right: &[u8]) -> bool {
    // The length is no secret, as every token has the same one.
    left.len() == right.len()
      && left
        .iter()
        .zip(right)
        .fold(0u8, |difference, (a, b)| difference | (a ^ b))
        == 0
  }
}
