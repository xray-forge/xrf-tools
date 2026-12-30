use gltf::json::Root;
use xrf_error::XrfResult;

use crate::gltf_container::GltfContainer;

/// Reads the document of a `.glb` or a `.gltf` without its arrays. References in it are not checked.
///
/// # Errors
///
/// Returns an error when the bytes are neither, or the document does not read.
pub fn read_gltf_document(bytes: &[u8]) -> XrfResult<Root> {
  Ok(GltfContainer::read(bytes)?.root)
}
