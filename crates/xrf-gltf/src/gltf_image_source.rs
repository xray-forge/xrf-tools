/// Where the picture of an image is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GltfImageSource<'a> {
  /// In the arrays of the glTF file.
  Buffer(&'a [u8]),
  /// In a file of its own, by its path from the directory of the glTF file, with `/` separators.
  File(String),
  /// In the document as text, or at an address that is no path, as it is written.
  Text(&'a str),
}
