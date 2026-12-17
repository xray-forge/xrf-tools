use bytes::Bytes;
use image::RgbaImage;
use uuid::Uuid;
use xrf_dds::DdsPng;
use xrf_error::XrfResult;

/// One image of a draft as the page is served it, named by an id no other image has, so it is read once however many
/// drafts show it.
#[derive(Clone)]
pub(crate) struct EquipmentDraftImage {
  pub id: Uuid,
  /// The image as a PNG.
  pub preview: Bytes,
}

impl EquipmentDraftImage {
  /// # Errors
  ///
  /// Returns an error when the image cannot be encoded.
  pub(crate) fn encode(image: &RgbaImage) -> XrfResult<Self> {
    Ok(Self {
      id: Uuid::new_v4(),
      preview: Bytes::from(DdsPng::encode(image)?.bytes),
    })
  }
}
