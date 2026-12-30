use xrf_collections::BTreeMap;
use xrf_vfs::XrayLogicalPath;

/// Clips of a motion bank, or of a part of it, written as one glTF file.
#[derive(Debug)]
pub struct ImportedClips {
  /// Place of the written file in its tree.
  pub path: XrayLogicalPath,
  /// The `.glb` file.
  pub bytes: Vec<u8>,
  pub clips: usize,
  /// Clips, and the bones whose translation was left out of them because it is not a number.
  pub skipped_translations: BTreeMap<String, Vec<String>>,
}
