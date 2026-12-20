use xrf_error::XrfResult;
use xrf_renderer_contract::RenderAssetSource;

/// A source holding no textures: every request still takes a slot, which loads as missing.
pub(crate) struct EmptySource;

impl RenderAssetSource for EmptySource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    Ok(None)
  }
}
