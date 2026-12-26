use bytes::Bytes;

/// Answer of a route: its bytes and their media type.
#[derive(Debug, PartialEq, Eq)]
pub struct TransportResponse {
  pub(crate) bytes: Bytes,
  pub(crate) media_type: &'static str,
}

impl TransportResponse {
  /// Media type of raw bytes.
  pub(crate) const OCTETS: &'static str = "application/octet-stream";

  /// Media type of a picture encoded by the backend.
  pub(crate) const PNG: &'static str = "image/png";

  /// Creates an answer of raw bytes; a shared buffer is served without a copy.
  pub fn octets(bytes: impl Into<Bytes>) -> Self {
    Self {
      bytes: bytes.into(),
      media_type: Self::OCTETS,
    }
  }

  /// Creates an answer of a PNG picture; a shared buffer is served without a copy.
  pub fn png(bytes: impl Into<Bytes>) -> Self {
    Self {
      bytes: bytes.into(),
      media_type: Self::PNG,
    }
  }
}
