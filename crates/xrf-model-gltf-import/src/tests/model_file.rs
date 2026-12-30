use xrf_error::{XrfError, XrfResult};
use xrf_gltf::json::{Index, Node};
use xrf_gltf::{GltfBuilder, GltfFile, GltfFormat};

/// Writes the model whose root node `create` returns, and reads the file again.
pub(crate) fn create_file(create: impl FnOnce(&mut GltfBuilder) -> Index<Node>) -> XrfResult<GltfFile> {
  let mut builder: GltfBuilder = GltfBuilder::new("test");
  let root: Index<Node> = create(&mut builder);
  let bytes: Vec<u8> = builder.into_content(root, GltfFormat::Binary, "test")?.bytes;

  GltfFile::read(&bytes, |path| Err(XrfError::not_found(path.to_owned())))
}
