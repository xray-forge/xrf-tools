use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_vfs::{XrayAsset, XrayInputAnswer, XrayLogicalPath, XraySearch};

/// Paths that a sound may be at, one for each format it can have.
///
/// In one root a WAV comes before an Ogg, which may be what was encoded from it. A mod's file comes before the game's in
/// any format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundPaths([XrayLogicalPath; 2]);

impl SoundPaths {
  /// Creates the paths of `sound`, its path under `sounds` without the extension.
  ///
  /// # Errors
  ///
  /// Returns an error when `sound` is no path.
  pub fn new(sound: &str) -> XrfResult<Self> {
    let create = |extension: XrayExtension| XrayLogicalPath::new(&format!("sounds\\{sound}.{extension}"));

    Ok(Self([create(XrayExtension::Wav)?, create(XrayExtension::Ogg)?]))
  }

  /// Finds the file that plays as the sound, or `None` for a sound that the tree of `search` lacks.
  pub fn find(&self, search: &XraySearch) -> Option<XrayAsset> {
    search.find_first(&self.0)
  }

  /// Returns what `search` answers for each path. While the answers stay the same, so does the file that plays.
  pub fn answer(&self, search: &XraySearch) -> [XrayInputAnswer; 2] {
    self
      .0
      .each_ref()
      .map(|path| search.answer_file(path.as_str()).unwrap_or_default())
  }
}
