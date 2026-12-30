/// Reason a part of a model gives no mesh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrayMeshError {
  /// The part stores its geometry in a form that is not read, such as a container outside the file.
  Unsupported(String),
  /// The part contradicts itself.
  Malformed(String),
}
