use xrf_error::XrfResult;
use xrf_fs::UnpackedDirectory;
use xrf_vfs::XrayLogicalPath;

use crate::form::source_match::SourceMatch;

/// A file of the gamedata as the files rawdata holds it as, which stand together in one directory.
pub(crate) trait SourceForm: Sync {
  /// The directory of rawdata the files of `asset` stand in. A form holding a file as a directory names it as the file;
  /// another shares one with the files of other assets.
  ///
  /// # Errors
  ///
  /// Returns an error when the asset is none the form is of.
  fn get_directory(&self, asset: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    Ok(asset.clone())
  }

  /// Whether `name` is one of the files `asset` can be held as.
  fn holds(&self, asset: &XrayLogicalPath, name: &str) -> bool;

  /// Unpacks the `bytes` of `asset` into `directory`.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not of the form's format, or hold what its files cannot say.
  fn unpack(&self, asset: &XrayLogicalPath, bytes: Vec<u8>, directory: &mut UnpackedDirectory) -> XrfResult;

  /// Packs the files of `directory` into the bytes of `asset`.
  ///
  /// # Errors
  ///
  /// Returns an error naming what does not read or is missing, or what the packed file cannot hold.
  fn pack(&self, asset: &XrayLogicalPath, directory: &UnpackedDirectory) -> XrfResult<Vec<u8>>;

  /// How `packed` stands in the game for the `original` bytes of `asset`. Only the same bytes do, unless the form knows
  /// what the game makes of them.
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
