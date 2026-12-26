use crate::asset::XrayAsset;

/// Content directly inside one logical directory.
#[derive(Clone, Debug, Default)]
pub struct XrayDirectoryListing {
  /// Names of the directories directly inside, sorted, without their parent path.
  pub directories: Vec<String>,
  /// Winning entries directly inside, sorted by logical path.
  pub files: Vec<XrayAsset>,
}

impl XrayDirectoryListing {
  /// Returns whether the listing holds no directory and no file.
  pub fn is_empty(&self) -> bool {
    self.directories.is_empty() && self.files.is_empty()
  }
}
