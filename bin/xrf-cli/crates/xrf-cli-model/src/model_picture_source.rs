/// Where a picture of a model is.
pub(crate) enum ModelPictureSource<'a> {
  /// In the arrays of the model.
  Inside(&'a [u8]),
  /// In a file beside the model, by its path from there.
  Beside(String),
  /// Nowhere: the file that the model names is not there.
  Lost,
  /// In the document as text.
  Text(&'a str),
}
