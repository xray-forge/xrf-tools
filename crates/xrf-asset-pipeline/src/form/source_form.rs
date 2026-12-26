use xrf_error::XrfResult;
use xrf_fs::UnpackedDirectory;
use xrf_vfs::XrayLogicalPath;

use crate::form::source_match::SourceMatch;

/// Conversion between a gamedata file and the rawdata files that stand for it, all in one directory.
pub(crate) trait SourceForm: Sync {
  /// Returns the rawdata directory of the files of `asset`. It is either named as the file, or shared with the files of
  /// other assets.
  ///
  /// # Errors
  ///
  /// Returns an error when the asset is not of this form.
  fn get_directory(&self, asset: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    Ok(asset.clone())
  }

  /// Returns whether `name` is one of the files that `asset` can be unpacked into.
  fn holds(&self, asset: &XrayLogicalPath, name: &str) -> bool;

  /// Unpacks the `bytes` of `asset` into `directory`.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not of the form's format, or contain something its files cannot express.
  fn unpack(&self, asset: &XrayLogicalPath, bytes: Vec<u8>, directory: &mut UnpackedDirectory) -> XrfResult;

  /// Packs the files of `directory` into the bytes of `asset`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file that is missing or does not read, or the content that the packed file cannot
  /// store.
  fn pack(&self, asset: &XrayLogicalPath, directory: &UnpackedDirectory) -> XrfResult<Vec<u8>>;

  /// Compares the `packed` bytes of `asset` with the `original` ones. By default only identical bytes match.
  ///
  /// # Errors
  ///
  /// Returns an error when either does not read.
  fn compare(&self, _asset: &XrayLogicalPath, packed: &[u8], original: &[u8]) -> XrfResult<SourceMatch> {
    Ok(if packed == original {
      SourceMatch::Identical
    } else {
      SourceMatch::Different(String::from("packing its unpacked files would not give its bytes back"))
    })
  }
}
