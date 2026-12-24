/// One definition file as its layer holds it.
#[derive(Clone, Debug)]
pub struct DefinitionSource {
  /// The path issues name it by, which tells it from another layer's file.
  pub path: String,
  /// Its text, UTF-8.
  pub bytes: Vec<u8>,
}
