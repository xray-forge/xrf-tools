/// File beside a glTF file that holds its arrays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GltfBufferFile {
  /// Path from the directory of the glTF file, with `/` separators.
  pub path: String,
  pub bytes: Vec<u8>,
}
