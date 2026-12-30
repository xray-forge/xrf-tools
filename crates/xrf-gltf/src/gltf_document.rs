use gltf::binary::Glb;
use gltf::json::Root;
use xrf_error::{XrfError, XrfResult};

/// Reads the document of a `.glb` without its buffer. References in it are not checked.
///
/// # Errors
///
/// Returns an error when the bytes are no `.glb` or its document does not read.
pub fn read_glb_document(glb: &[u8]) -> XrfResult<Root> {
  let file: Glb<'_> = Glb::from_slice(glb).map_err(|error| XrfError::invalid(format!("Not a .glb file: {error}")))?;

  Root::from_slice(&file.json).map_err(|error| XrfError::invalid(format!("The glTF document does not read: {error}")))
}
