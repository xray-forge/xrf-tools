use xrf_anm::AnmFile;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::level::{LevelSource, SelectedLevel};

/// Change event name of the object motions part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_OBJECT_MOTIONS_PART: &str = "objectMotions";

/// Inputs of the object motions moving zones follow, each where it was looked for; the renderer holds the motions.
pub struct LevelObjectMotionsPart;

impl SessionPart for LevelObjectMotionsPart {
  type Value = ();

  const NAME: &'static str = LEVEL_OBJECT_MOTIONS_PART;

  const IS_POOLED: bool = false;
}

impl LevelObjectMotionsPart {
  /// `$game_anims$` directory, searched for motions missing from the level folder.
  const GAME_ANIMS_DIRECTORY: &'static str = "anims";

  /// Reads an object motion by name from the level folder (`$level$`), else `$game_anims$`, as
  /// `CObjectAnimator::LoadMotions` does, recording its inputs.
  ///
  /// # Errors
  ///
  /// Returns an error when the motion is not an `.anm` file, is missing, or cannot be read.
  pub(crate) fn read(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch, name: &str) -> XrfResult<AnmFile> {
    current
      .parts
      .record_read::<Self, _>(search, |search| Self::read_recorded(&current.source, search, name))
  }

  /// Reads the motion through `search`.
  fn read_recorded(source: &LevelSource, search: &XraySearch, name: &str) -> XrfResult<AnmFile> {
    // todo: Read `.anms` files, several motions of which `Play(true)` plays the first; no shipped spawn names one.
    if !XrayExtension::Anm.matches(name) {
      return Err(XrfError::new_not_implemented_error(format!(
        "Object motion '{name}' is not an '.anm' file"
      )));
    }

    let bytes: Vec<u8> = match source.read_optional_file(search, name)? {
      Some(bytes) => bytes,
      None => search.read(&format!("{}\\{name}", Self::GAME_ANIMS_DIRECTORY))?,
    };

    AnmFile::read_from_bytes(bytes)
      .map_err(|error| XrfError::new_invalid_error(format!("Object motion '{name}' cannot be read: {error}")))
  }
}
