use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use xrf_collections::HashSet;
use xrf_extension::XrayExtension;
use xrf_renderer::{RenderCommand, RenderQueue};
use xrf_renderer_contract::get_texture_name;
use xrf_vfs::XrayRoots;

/// Watcher of the roots shown levels and models read, reloading each drawn texture whose file any program writes.
pub(crate) struct TextureWatcher {
  /// `None` when no watcher could start; textures then reload only on the application's own writes.
  watcher: Option<Mutex<RecommendedWatcher>>,
  watched: Mutex<HashSet<PathBuf>>,
}

impl TextureWatcher {
  /// Quiet time that ends a burst of writes, so a file written in parts reloads once.
  const SETTLE: Duration = Duration::from_millis(250);

  /// Creates a watcher that sends the changed textures to `queue`.
  pub(crate) fn new(queue: RenderQueue) -> Self {
    let (sender, receiver): (Sender<String>, Receiver<String>) = channel();
    let watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
      let Ok(event) = event else {
        return;
      };

      if matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_)) {
        for name in event.paths.iter().filter_map(|path| Self::find_texture_name(path)) {
          let _ = sender.send(name);
        }
      }
    });

    let watcher: Option<Mutex<RecommendedWatcher>> = match watcher {
      Ok(watcher) => std::thread::Builder::new()
        .name("xrf-texture-watcher".into())
        .spawn(move || Self::forward(&receiver, &queue))
        .inspect_err(|error| log::warn!("Textures will not reload as their files change: {error}"))
        .ok()
        .map(|_| Mutex::new(watcher)),
      Err(error) => {
        log::warn!("Textures will not reload as their files change: {error}");

        None
      }
    };

    Self {
      watcher,
      watched: Mutex::default(),
    }
  }

  /// Watches every root not watched yet, with its subdirectories.
  pub(crate) fn watch(&self, roots: &XrayRoots) {
    let Some(watcher) = &self.watcher else {
      return;
    };
    let mut watched = self.lock_watched();

    for root in &roots.roots {
      if !root.path.is_dir() || watched.contains(&root.path) {
        continue;
      }

      let started: notify::Result<()> = watcher
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .watch(&root.path, RecursiveMode::Recursive);

      match started {
        Ok(()) => {
          watched.insert(root.path.clone());
        }
        Err(error) => log::warn!(
          "Textures under '{}' will not reload as their files change: {error}",
          root.path.display()
        ),
      }
    }
  }

  /// Returns whether `path` lies under a watched root, so its texture reloads by itself.
  pub(crate) fn is_watched(&self, path: &Path) -> bool {
    self.watcher.is_some() && self.lock_watched().iter().any(|root| path.starts_with(root))
  }

  /// Returns the texture name of a `.dds` or `.seq` file: lowercase, without the extension; `None` for any other file.
  pub(crate) fn find_texture_name(path: &Path) -> Option<String> {
    [XrayExtension::Dds, XrayExtension::Seq]
      .iter()
      .any(|extension| extension.matches_path(path))
      .then(|| path.file_stem())
      .flatten()
      .map(|stem| get_texture_name(&stem.to_string_lossy()))
  }

  /// Sends the renderer the names of written textures, one settled burst at a time.
  fn forward(receiver: &Receiver<String>, queue: &RenderQueue) {
    while let Ok(first) = receiver.recv() {
      let mut names: HashSet<String> = HashSet::from([first]);

      loop {
        match receiver.recv_timeout(Self::SETTLE) {
          Ok(name) => {
            names.insert(name);
          }
          Err(RecvTimeoutError::Timeout) => break,
          Err(RecvTimeoutError::Disconnected) => return,
        }
      }

      queue.send(RenderCommand::ReloadTextures {
        names: names.into_iter().collect(),
      });
    }
  }

  /// Locks the watched roots; entries are inserted whole, so the set is valid even after a panic.
  fn lock_watched(&self) -> MutexGuard<'_, HashSet<PathBuf>> {
    self.watched.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
