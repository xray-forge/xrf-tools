use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfBuilder;
use xrf_gltf::json::{Index, Mesh, Node, Root, serialize};
use xrf_hash::ContentKey;

/// Indices of what a model's file names after the model itself.
pub(crate) struct ModelKey {
  pub(crate) mesh: Index<Mesh>,
  pub(crate) nodes: [Index<Node>; 2],
}

impl ModelKey {
  /// Returns the key of all that `builder` holds, but for the materials and the names after the model.
  ///
  /// # Errors
  ///
  /// Returns an error when the document does not serialize.
  pub(crate) fn compute(&self, builder: &GltfBuilder) -> XrfResult<[u8; 16]> {
    let mut document: Root = builder.get_document().clone();

    document.materials.clear();
    document.textures.clear();
    document.images.clear();
    document.meshes[self.mesh.value()].name = None;

    for node in self.nodes {
      document.nodes[node.value()].name = None;
    }

    for part in document.meshes.iter_mut().flat_map(|it| &mut it.primitives) {
      part.material = None;
    }

    let document: Vec<u8> = serialize::to_vec(&document)
      .map_err(|error| XrfError::invalid(format!("The glTF document does not write: {error}")))?;

    Ok(ContentKey::of_parts(&[&document, builder.get_buffer()]))
  }
}
