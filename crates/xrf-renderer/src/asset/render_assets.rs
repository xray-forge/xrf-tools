use xrf_error::{XrfError, XrfResult};

/// Files under `assets/` keyed by their path there, embedded by the build script.
const EMBEDDED: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/render_assets.rs"));

/// Pictures and tables compiled into the renderer from `assets/`.
pub(crate) struct RenderAssets;

impl RenderAssets {
  /// Asset directory in the checkout, written only by the asset generators.
  #[cfg(test)]
  pub(crate) const SOURCE: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets");

  /// Returns the bytes of an asset by its path under `assets/`, such as `smaa/area.png`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the path when no asset has it.
  pub(crate) fn read(path: &str) -> XrfResult<&'static [u8]> {
    EMBEDDED
      .iter()
      .find(|(name, _)| *name == path)
      .map(|(_, bytes)| *bytes)
      .ok_or_else(|| XrfError::internal(format!("The renderer holds no asset '{path}'")))
  }
}
