use std::path::Path;

use xrf_vfs::XrayRoots;

use crate::renderer::Renderer;
use crate::texture::texture_watcher::TextureWatcher;

/// Reloads drawn textures when their files change.
///
/// Texture files under the watched roots reload by themselves; the application reports files it writes elsewhere.
pub struct TextureReloads {
  watcher: TextureWatcher,
  renderer: Renderer,
}

impl TextureReloads {
  /// Creates the reloads of what `renderer` draws, watching no root yet.
  pub fn new(renderer: Renderer) -> Self {
    Self {
      watcher: TextureWatcher::new(renderer.get_queue()),
      renderer,
    }
  }

  /// Watches the roots of a shown source for written texture files.
  pub fn watch(&self, roots: &XrayRoots) {
    self.watcher.watch(roots);
  }

  /// Reloads the textures among `paths`, files the application wrote, skipping those under a watched root.
  pub fn reload_written<T: AsRef<Path>>(&self, paths: &[T]) {
    let names: Vec<String> = paths
      .iter()
      .map(AsRef::as_ref)
      .filter(|path| !self.watcher.is_watched(path))
      .filter_map(TextureWatcher::find_texture_name)
      .collect();

    self.renderer.reload_textures(names);
  }
}
