use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};

/// Watches the shader sources in a debug build and tells the render thread when one was written.
pub(crate) struct ShaderWatcher {
  /// `None` in a release build, or where the platform refused a watcher; shaders then never reload.
  watcher: Option<RecommendedWatcher>,
  is_changed: Arc<AtomicBool>,
}

impl ShaderWatcher {
  /// Creates a watcher over the sources under `root` in a debug build, or one that never reports a change in a release
  /// build.
  pub(crate) fn new(root: &Path) -> Self {
    let is_changed: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));

    Self {
      watcher: cfg!(debug_assertions)
        .then(|| Self::watch(root, Arc::clone(&is_changed)))
        .flatten(),
      is_changed,
    }
  }

  /// Returns whether a shader source was written since the last call.
  pub(crate) fn take_changed(&self) -> bool {
    self.watcher.is_some() && self.is_changed.swap(false, Ordering::AcqRel)
  }

  fn watch(root: &Path, is_changed: Arc<AtomicBool>) -> Option<RecommendedWatcher> {
    let watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
      let Ok(event) = event else {
        return;
      };
      let is_shader: bool = event
        .paths
        .iter()
        .any(|path| path.extension().is_some_and(|extension| extension == "wgsl"));

      if is_shader && matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_)) {
        is_changed.store(true, Ordering::Release);
      }
    });

    match watcher.and_then(|mut watcher| watcher.watch(root, RecursiveMode::Recursive).map(|()| watcher)) {
      Ok(watcher) => Some(watcher),
      Err(error) => {
        log::warn!("Shaders will not reload as their files change: {error}");

        None
      }
    }
  }
}
