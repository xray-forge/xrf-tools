use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_vfs::{XrayAsset, XrayInputAnswer, XrayLogicalPath, XraySearch};

/// Paths that a sound may be at: that of the one file its full path names, or one for each format of a name of X-Ray's.
///
/// In one root a WAV comes before a FLAC and both before an Ogg, which may be what was encoded from them. A mod's file
/// comes before the game's in any format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundPaths(Vec<XrayLogicalPath>);

impl SoundPaths {
  /// Directory of the sounds in a tree.
  pub const DIRECTORY: &'static str = "sounds";

  /// Extensions of a sound, the first of which plays in one root.
  pub const FORMATS: [XrayExtension; 3] = [XrayExtension::Wav, XrayExtension::Flac, XrayExtension::Ogg];

  /// Creates the paths of `sound`: the full path of a file ([`Self::is_file`]), or a path under `sounds` without the
  /// extension, as X-Ray names a sound.
  ///
  /// # Errors
  ///
  /// Returns an error when `sound` is no path.
  pub fn new(sound: &str) -> XrfResult<Self> {
    if Self::is_file(sound) {
      return Ok(Self(vec![XrayLogicalPath::new(sound)?]));
    }

    Self::FORMATS
      .iter()
      .map(|extension| XrayLogicalPath::new(&format!("{}\\{sound}.{extension}", Self::DIRECTORY)))
      .collect::<XrfResult<Vec<XrayLogicalPath>>>()
      .map(Self)
  }

  /// Returns whether `sound` is the full path of a file, such as `sounds\shot.ogg`: it starts at `sounds` and ends with
  /// the extension of a sound.
  pub fn is_file(sound: &str) -> bool {
    XrayLogicalPath::normalize(sound).is_ok_and(|path| {
      XrayLogicalPath::is_component_prefix(&path, Self::DIRECTORY)
        && Self::FORMATS
          .iter()
          .any(|extension| path.ends_with(&format!(".{extension}")))
    })
  }

  /// Returns the name that X-Ray's data has for the sound in the file at `path`, or `None` for a file that is no sound.
  pub fn find_name(path: &XrayLogicalPath) -> Option<&str> {
    let (name, _) = path.strip_prefix(Self::DIRECTORY).ok()??.rsplit_once('.')?;
    let is_path: bool = XrayLogicalPath::normalize(name).is_ok_and(|it| it == name);

    (is_path && Self::FORMATS.iter().any(|it| path.has_extension(*it))).then_some(name)
  }

  /// Finds the file that plays as the sound, or `None` for a sound that the tree of `search` lacks.
  pub fn find(&self, search: &XraySearch) -> Option<XrayAsset> {
    search.find_first(&self.0)
  }

  /// Returns what `search` answers for each path. While the answers stay the same, so does the file that plays.
  pub fn answer(&self, search: &XraySearch) -> Vec<XrayInputAnswer> {
    self
      .0
      .iter()
      .map(|path| search.answer_file(path.as_str()).unwrap_or_default())
      .collect()
  }
}
