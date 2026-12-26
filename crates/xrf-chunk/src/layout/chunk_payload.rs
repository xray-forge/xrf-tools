use xrf_error::XrfResult;

use crate::writer::chunk_writer::ChunkWriter;

/// One chunk's id and payload without the header, either kept as stored or waiting in a [`crate::ChunkSequence`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkPayload {
  pub id: u32,
  /// Payload exactly as stored.
  pub bytes: Vec<u8>,
}

impl ChunkPayload {
  /// Frames the payload under its id and appends it to `destination`.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload is larger than a chunk can declare.
  pub fn write(&self, destination: &mut ChunkWriter) -> XrfResult {
    ChunkWriter::write_framed(destination, self.id, &self.bytes)?;

    Ok(())
  }
}
