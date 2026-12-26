use std::path::PathBuf;

/// Locator of the native libraries the renderer loads by path, such as DXC and the DLSS runtime.
///
/// The renderer never searches for one itself.
pub trait LibraryLocator: Send + Sync + 'static {
  /// Returns the path of the native library `file`, such as `dxcompiler.dll`, or `None` when the application ships
  /// none.
  fn locate_library(&self, file: &str) -> Option<PathBuf>;
}
