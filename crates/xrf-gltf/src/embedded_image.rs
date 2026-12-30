/// Picture that a `.glb` holds itself, with no reference to a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmbeddedImage<'a> {
  /// Place in the list of images of the document.
  pub index: usize,
  /// Whole file of the picture.
  pub bytes: &'a [u8],
  /// Names of the materials whose base colour it is, sorted.
  pub materials: Vec<&'a str>,
}
