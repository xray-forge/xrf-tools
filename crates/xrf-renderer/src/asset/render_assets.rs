use xrf_error::{XrfError, XrfResult};

/// Every file under `assets/`, by its path there, as the build script embeds them.
const EMBEDDED: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/render_assets.rs"));

/// The pictures and tables the renderer draws with, compiled into it from `assets/` as its shaders are.
pub(crate) struct RenderAssets;

impl RenderAssets {
  /// Where the assets are kept in the checkout, which only their generators write.
  #[cfg(test)]
  pub(crate) const SOURCE: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets");

  /// The bytes of an asset by its path under `assets/`, such as `smaa/area.png`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the path when no asset has it.
  pub(crate) fn read(path: &str) -> XrfResult<&'static [u8]> {
    EMBEDDED
      .iter()
      .find(|(name, _)| *name == path)
      .map(|(_, bytes)| *bytes)
      .ok_or_else(|| XrfError::new_internal_error(format!("The renderer holds no asset '{path}'")))
  }
}
