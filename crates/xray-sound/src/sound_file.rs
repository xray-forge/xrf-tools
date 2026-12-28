use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_sound::VorbisFile;

use crate::parameters::xray_sound_comment_version::XraySoundCommentVersion;
use crate::parameters::xray_sound_parameters::XraySoundParameters;
use crate::sound_metadata::SoundMetadata;

/// Properties the engine reads from an Ogg/Vorbis sound when it loads it, `CSoundRender_Source::LoadWave`.
#[derive(Clone, Debug, PartialEq)]
pub struct SoundFile {
  pub vorbis: VorbisFile,
  pub metadata: SoundMetadata,
}

impl SoundFile {
  /// Bytes [`Self::read_parameters_from_head`] needs from a sound's start. They cover the first two Ogg pages, which
  /// end within 4.3 KB in every shipped sound.
  pub const PARAMETERS_HEAD_SIZE: usize = 8 * 1024;

  /// Reads a sound file as [`VorbisFile::read_from_path`] does, and its X-Ray metadata.
  pub fn read_from_path<P>(path: P) -> XrfResult<Self>
  where
    P: AsRef<Path>,
  {
    Self::read(VorbisFile::read_from_path(&path)?).map_err(|error| Self::new_path_error(path.as_ref(), &error))
  }

  /// Reads a sound held in memory, as [`Self::read_from_path`] does.
  pub fn read_from_bytes(bytes: &[u8]) -> XrfResult<Self> {
    Self::read(VorbisFile::read_from_bytes(bytes)?)
  }

  /// Reads a sound file and decodes its whole audio stream to check it.
  pub fn read_strictly_from_path<P>(path: P) -> XrfResult<Self>
  where
    P: AsRef<Path>,
  {
    Self::read(VorbisFile::read_strictly_from_path(&path)?).map_err(|error| Self::new_path_error(path.as_ref(), &error))
  }

  /// Reads a sound held in memory and decodes its whole audio stream to check it.
  pub fn read_strictly_from_bytes(bytes: &[u8]) -> XrfResult<Self> {
    Self::read(VorbisFile::read_strictly_from_bytes(bytes)?)
  }

  /// Reads the parameters the engine plays a sound with from its first [`Self::PARAMETERS_HEAD_SIZE`] bytes, or from
  /// all of a shorter sound.
  ///
  /// # Errors
  ///
  /// Returns an error when `head` ends before the page that holds the comment header does, or a header is invalid.
  pub fn read_parameters_from_head(head: &[u8]) -> XrfResult<XraySoundParameters> {
    Ok(SoundMetadata::read(&VorbisFile::read_comments_from_head(head)?)?.get_parameters())
  }

  /// Returns the sound's bytes with `parameters` as its X-Ray comment, the version 3 block
  /// `CSoundManager::MakeGameSound` writes.
  ///
  /// A first comment that is an X-Ray block is replaced. Any other first comment, every later comment and the audio
  /// packets are kept.
  ///
  /// # Errors
  ///
  /// Returns an error for parameters [`XraySoundParameters::validate`] refuses, and for bytes that
  /// [`VorbisFile::rewrite_comments`] refuses.
  pub fn write_parameters(bytes: &[u8], parameters: &XraySoundParameters) -> XrfResult<Vec<u8>> {
    let written: Vec<u8> = parameters.write()?;

    VorbisFile::rewrite_comments(bytes, |comments| match comments.first_mut() {
      Some(first) if XraySoundCommentVersion::read(first).is_some() => *first = written,
      _ => comments.insert(0, written),
    })
  }

  fn read(vorbis: VorbisFile) -> XrfResult<Self> {
    Ok(Self {
      metadata: SoundMetadata::read(&vorbis.comments)?,
      vorbis,
    })
  }

  fn new_path_error(path: &Path, error: &XrfError) -> XrfError {
    XrfError::invalid(format!("Failed to read sound {}: {error}", format_path(path)))
  }
}
