use serde::Serialize;
use xrf_texture::ImageShape;

/// Shape and media type of a picture that the webview draws itself.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ImageDescriptor {
  /// Absent when the bytes have no header of a known picture format.
  pub shape: Option<ImageShape>,
  /// Media type to serve the bytes as, taken from the file extension.
  pub media_type: String,
}
