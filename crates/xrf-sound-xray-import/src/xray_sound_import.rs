use xray_sound::{SoundFile, SoundMetadata, XraySoundGameType, XraySoundParameters};
use xray_thm::ThmSoundFile;
use xrf_error::{XrfError, XrfResult};
use xrf_sound_definition::{SoundMask, SoundSettings};
use xrf_vfs::XrayLogicalPath;

use crate::imported_sound::ImportedSound;

/// Reader of the settings that X-Ray keeps in its sounds.
pub struct XraySoundImport;

impl XraySoundImport {
  /// Bytes that [`Self::read_ogg_head`] needs from a sound's start.
  pub const OGG_HEAD_SIZE: usize = SoundFile::PARAMETERS_HEAD_SIZE;

  /// Returns the name of the sound in the file at `path` under `sounds`: the path in lower case, without the extension.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is no path, or no rule could name the sound.
  pub fn name_sound(path: &str) -> XrfResult<String> {
    let path: String = XrayLogicalPath::normalize(path)?;
    let name: &str = path.rsplit_once('.').map_or(path.as_str(), |(name, _)| name);

    // A quote or a line break would end the name in a definition file.
    let is_writable: bool = !name.contains(|it: char| it == '"' || it.is_control());

    if is_writable && SoundMask::new(name).is_ok_and(|it| it.is_exact() && it.as_str() == name) {
      Ok(String::from(name))
    } else {
      Err(XrfError::invalid(format!("No rule can name the sound '{path}'")))
    }
  }

  /// Reads the comment of the game's sound in `bytes`. One without a comment has X-Ray's defaults.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are no Ogg/Vorbis sound, X-Ray would refuse the comment, or it holds a value below
  /// zero, which no setting can be.
  pub fn read_ogg(bytes: &[u8]) -> XrfResult<ImportedSound> {
    match SoundFile::read_from_bytes(bytes)?.metadata {
      SoundMetadata::EngineDefaults => ImportedSound::read(None),
      SoundMetadata::XRay { parameters, .. } => ImportedSound::read(Some(&parameters)),
    }
  }

  /// Reads the settings of the game's sound from its first [`Self::OGG_HEAD_SIZE`] bytes, or from all of a shorter one.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_ogg`] does, though what follows the comment is not checked.
  pub fn read_ogg_head(head: &[u8]) -> XrfResult<SoundSettings> {
    Ok(ImportedSound::read(Some(&SoundFile::read_parameters_from_head(head)?))?.settings)
  }

  /// Reads the `thumbnail` of the SDK's `.wav`, the `.thm` beside it. A sound without one has X-Ray's defaults, as in
  /// the SDK.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are no thumbnail of a sound, or the game would refuse a sound encoded by it.
  pub fn read_wave(thumbnail: Option<Vec<u8>>) -> XrfResult<ImportedSound> {
    let Some(thumbnail) = thumbnail else {
      return ImportedSound::read(None);
    };
    let thumbnail: ThmSoundFile = ThmSoundFile::read_from_bytes(thumbnail)?;
    let parameters: XraySoundParameters = XraySoundParameters {
      min_distance: thumbnail.min_distance,
      max_distance: thumbnail.max_distance,
      base_volume: thumbnail.get_base_volume(),
      game_type: XraySoundGameType::from(thumbnail.game_type),
      max_ai_distance: thumbnail.get_max_ai_distance(),
    };

    parameters.validate()?;

    Ok(ImportedSound {
      quality: Some(thumbnail.quality),
      ..ImportedSound::read(Some(&parameters))?
    })
  }
}
