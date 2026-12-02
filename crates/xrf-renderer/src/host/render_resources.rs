use std::path::PathBuf;

use xrf_error::XrfResult;

/// Where the renderer's resources are kept in its checkout, which an application packages and a development build
/// reads.
pub const RENDER_RESOURCES_SOURCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets");

/// The files the renderer ships with beside its code, kept under [`RENDER_RESOURCES_SOURCE`]: the application packages
/// them and reads them, the renderer never opens one.
pub trait RenderResources: Send + Sync + 'static {
  /// The bytes of a bundled file, by its path under the resources, such as `smaa/area.png`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file when it cannot be read.
  fn read_bundled(&self, path: &str) -> XrfResult<Vec<u8>>;

  /// Where a bundled file stands on disk, for one loaded by its path rather than read, such as a library; none where
  /// the resources do not hold it.
  fn locate_bundled(&self, path: &str) -> Option<PathBuf>;
}
