use xrf_vfs::XrayAsset;

/// Where a picture of a model is.
pub(crate) enum ModelPictureSource<'a> {
  /// In the arrays of the model.
  Inside(&'a [u8]),
  /// In a file beside the model, which may be in another root.
  Beside {
    /// Path from the model's directory, as the model names it.
    path: String,
    asset: XrayAsset,
  },
  /// Nowhere: the file that the model names is not there.
  Lost,
  /// In the document as text, or at an address that is no path.
  Text(&'a str),
}
