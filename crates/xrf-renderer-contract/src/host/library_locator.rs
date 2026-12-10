use std::path::PathBuf;

/// Finds the native libraries the renderer loads by path, such as DXC and the DLSS runtime, where the application ships
/// them; the renderer never searches for one itself.
pub trait LibraryLocator: Send + Sync + 'static {
  /// Where native library `file`, such as `dxcompiler.dll`, stands on disk; none where the application ships none.
  fn locate_library(&self, file: &str) -> Option<PathBuf>;
}
