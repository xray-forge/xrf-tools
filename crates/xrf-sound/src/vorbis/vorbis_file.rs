use std::io::{Cursor, Read, Seek};
use std::path::Path;
use std::time::Duration;

use ogg::reading::PacketReader;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, format_path};

use crate::vorbis::vorbis_stream::VorbisStream;

/// Headers and length of an Ogg/Vorbis sound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VorbisFile {
  pub channels: u16,
  pub sample_rate: u32,
  /// Samples per channel, `ov_pcm_total`: the granule position of the stream's last page.
  pub samples_count: u64,
  /// The comment header's `user_comments` in order, `NAME=value` by convention and any bytes by the format.
  pub comments: Vec<Vec<u8>>,
}

impl VorbisFile {
  /// Reads the headers and length of a sound file, without checking the audio payload.
  ///
  /// A successful read means libvorbis opens the headers. Use [`Self::read_strictly_from_path`] to decode the audio
  /// too.
  pub fn read_from_path<P>(path: P) -> XrfResult<Self>
  where
    P: AsRef<Path>,
  {
    Self::read_from_path_with_strictness(path.as_ref(), false)
  }

  /// Reads a sound held in memory, as [`Self::read_from_path`] does.
  pub fn read_from_bytes(bytes: &[u8]) -> XrfResult<Self> {
    Self::read_from(Cursor::new(bytes), false).map_err(Self::new_memory_error)
  }

  /// Reads a sound file and decodes its whole audio stream to check it.
  pub fn read_strictly_from_path<P>(path: P) -> XrfResult<Self>
  where
    P: AsRef<Path>,
  {
    Self::read_from_path_with_strictness(path.as_ref(), true)
  }

  /// Reads a sound held in memory and decodes its whole audio stream to check it.
  pub fn read_strictly_from_bytes(bytes: &[u8]) -> XrfResult<Self> {
    Self::read_from(Cursor::new(bytes), true).map_err(Self::new_memory_error)
  }

  /// Reads the comments of a sound from its first bytes.
  ///
  /// # Errors
  ///
  /// Returns an error when `head` ends before the page that holds the comment header does, or a header is invalid.
  pub fn read_comments_from_head(head: &[u8]) -> XrfResult<Vec<Vec<u8>>> {
    VorbisStream::read_comment(&mut PacketReader::new(Cursor::new(head)))
      .map(|comment| comment.comments)
      .map_err(|error| XrfError::invalid(format!("Failed to read sound comments: {error}")))
  }

  /// Returns the sound's bytes with its comments as `edit` leaves them. The vendor string and the audio packets are
  /// kept.
  ///
  /// # Errors
  ///
  /// Returns an error for bytes that [`Self::read_from_bytes`] does not read or that carry a second Ogg stream.
  pub fn rewrite_comments(bytes: &[u8], edit: impl FnOnce(&mut Vec<Vec<u8>>)) -> XrfResult<Vec<u8>> {
    let mut reader: PacketReader<Cursor<&[u8]>> = PacketReader::new(Cursor::new(bytes));

    VorbisStream::read(&mut reader)
      .and_then(|mut stream| {
        edit(&mut stream.comment.comments);
        stream.rewrite(&mut reader)
      })
      .map_err(|error| XrfError::invalid(format!("Failed to write sound comments: {error}")))
  }

  /// Returns the sound's length.
  pub fn get_duration(&self) -> Duration {
    let sample_rate: u64 = u64::from(self.sample_rate);
    let nanoseconds: u64 = (self.samples_count % sample_rate) * 1_000_000_000 / sample_rate;

    Duration::new(
      self.samples_count / sample_rate,
      u32::try_from(nanoseconds).expect("a remainder of a second is under a billion nanoseconds"),
    )
  }

  fn read_from_path_with_strictness(path: &Path, is_strict: bool) -> XrfResult<Self> {
    File::open(path)
      .map_err(|error| format!("Could not open sound: {error}"))
      .and_then(|file| Self::read_from(file, is_strict))
      .map_err(|error| XrfError::invalid(format!("Failed to read sound {}: {error}", format_path(path))))
  }

  /// Reads a sound for both the path and the in-memory readers.
  fn read_from<R: Read + Seek>(source: R, is_strict: bool) -> Result<Self, String> {
    let mut reader: PacketReader<R> = PacketReader::new(source);
    let stream: VorbisStream = VorbisStream::read(&mut reader)?;

    if is_strict {
      stream.decode(&mut reader)?;
    }

    Ok(Self {
      channels: stream.identification.channels,
      sample_rate: stream.identification.sample_rate,
      samples_count: stream.read_samples_count(&mut reader.into_inner())?,
      comments: stream.comment.comments,
    })
  }

  fn new_memory_error(error: String) -> XrfError {
    XrfError::invalid(format!("Failed to read sound from memory: {error}"))
  }
}
