use gltf::json::Root;
use xrf_error::{XrfError, XrfResult};

use crate::glb_container::GlbContainer;

/// Reads the document of a `.glb` without its buffer. References in it are not checked.
///
/// # Errors
///
/// Returns an error when the bytes are no `.glb` or its document does not read.
pub fn read_glb_document(glb: &[u8]) -> XrfResult<Root> {
  let container: GlbContainer<'_> = GlbContainer::read(glb)?;

  Root::from_slice(&container.glb.json)
    .map_err(|error| XrfError::invalid(format!("The glTF document does not read: {error}")))
}
