use std::ffi::OsStr;
use std::path::Path;

use xrf_extension::XrayExtension;

/// Rule for the file names of multi-language JSON sources.
pub(crate) struct TranslationSourceName;

impl TranslationSourceName {
  /// Returns the stem of a source's file name, or `None` when the name is not a source's.
  ///
  /// The extension matches in any case, because the VFS lower-cases logical paths while a host walk sees the author's
  /// spelling. The stem keeps its case, which the build uses for its target. A name that is not Unicode is never a
  /// source.
  pub(crate) fn parse_stem<T: AsRef<OsStr> + ?Sized>(file_name: &T) -> Option<&str> {
    let file_name: &str = file_name.as_ref().to_str()?;

    if !XrayExtension::Json.matches(file_name) {
      return None;
    }

    file_name.rsplit_once('.').map(|(stem, _)| stem)
  }

  /// Returns whether the last component of a logical path names a source.
  ///
  /// Takes the name, because on Linux `Path::file_name` returns the whole of a `\`-separated logical path.
  pub(crate) fn is_name(file_name: &str) -> bool {
    Self::parse_stem(file_name).is_some()
  }

  /// Returns whether a host path names a source; use [`Self::is_name`] for a logical path.
  pub(crate) fn is_path(path: &Path) -> bool {
    path.file_name().and_then(Self::parse_stem).is_some()
  }
}
