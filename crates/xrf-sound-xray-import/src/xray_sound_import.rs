use xray_sound::{SoundFile, SoundMetadata, XraySoundGameType, XraySoundParameters};
use xray_thm::ThmSoundFile;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_sound_definition::{SoundMask, SoundSettings};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::imported_sound::ImportedSound;

/// Reader of the settings that X-Ray keeps in its sounds.
pub struct XraySoundImport;

impl XraySoundImport {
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

  /// Reads the settings that the sound `asset` holds itself: those in the comment of an Ogg, or the defaults for any
  /// other format, which has no such comment. Only the start of the Ogg is read, unless its comments are longer than that.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read_ogg`] does, though what follows the comment is not checked.
  pub fn read_settings(search: &XraySearch, asset: &XrayAsset) -> XrfResult<SoundSettings> {
    let path: &XrayLogicalPath = asset.get_logical_path();

    if !path.has_extension(XrayExtension::Ogg) {
      return Ok(SoundSettings::default());
    }

    let head: Vec<u8> = search.read_head(path.as_str(), SoundFile::PARAMETERS_HEAD_SIZE)?;

    match SoundFile::read_parameters_from_head(&head) {
      Ok(parameters) => Ok(ImportedSound::read(Some(&parameters))?.settings),
      // Other programs write covers and lyrics into the comments, which then end past the head.
      Err(_) if head.len() == SoundFile::PARAMETERS_HEAD_SIZE => {
        Ok(Self::read_ogg(&search.read_asset(asset)?)?.settings)
      }
      Err(error) => Err(error),
    }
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
