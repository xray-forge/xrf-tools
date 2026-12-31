use xrf_dds::{DdsEncoding, DdsMipChain, DdsMipFilter, DdsMipmaps, ImageFormat, Quality};
use xrf_error::XrfResult;
use xrf_model_gltf_import::ModelImageReference;
use xrf_vfs::XraySearch;

/// Texture made of a picture that a glTF model brings.
pub(crate) struct ModelImageTexture;

impl ModelImageTexture {
  /// Reads the picture as a DDS file with its mips, uncompressed so that a load does not wait for blocks to be encoded.
  ///
  /// # Errors
  ///
  /// Returns an error when the model or the picture does not read or decode.
  pub(crate) fn read(search: &XraySearch, image: &ModelImageReference) -> XrfResult<Vec<u8>> {
    let chain: DdsMipChain = DdsMipChain::build(image.read(search)?, DdsMipmaps::Filtered(DdsMipFilter::Kaiser))?;

    DdsEncoding::new(ImageFormat::Rgba8Unorm, Quality::Fast)
      .encode(&chain)?
      .write_to_bytes()
  }
}
