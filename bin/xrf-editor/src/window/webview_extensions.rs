//! Unpacked browser extensions from a developer's machine, loaded into the application window.
//!
//! Only a debug build on Windows loads any. Chrome extensions need WebView2, and on other targets `extensions_path`
//! expects compiled `.so` web process extensions instead. WebView2 Runtime `120.0.2210.55` or newer is required; older
//! runtimes ignore extensions silently.

use std::path::PathBuf;

use tauri::webview::WebviewWindowBuilder;
use tauri::{Manager, Runtime};
use xrf_fs::format_path;

/// Local browser extensions of the application window.
pub(super) struct WebviewExtensions;

impl WebviewExtensions {
  /// Enables every unpacked extension of the local extensions directory.
  pub(super) fn apply<R: Runtime, M: Manager<R>>(
    builder: WebviewWindowBuilder<'_, R, M>,
  ) -> WebviewWindowBuilder<'_, R, M> {
    match Self::resolve_directory() {
      Some(directory) => {
        log::info!("Loading webview extensions from '{}'", format_path(&directory));

        builder.browser_extensions_enabled(true).extensions_path(directory)
      }
      None => builder,
    }
  }

  /// Returns the directory of unpacked extensions, or `None` when it is empty or holds anything else.
  #[cfg(all(debug_assertions, windows))]
  fn resolve_directory() -> Option<PathBuf> {
    let directory: PathBuf = xrf_env_flags::EnvFlags::EDITOR_EXTENSIONS_DIR
      .read_path()
      .unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
          .join("extensions")
          .join("unpacked")
      });

    let entries: Vec<PathBuf> = xrf_fs::read_dir(&directory)
      .ok()?
      .flatten()
      .map(|entry| entry.path())
      .collect();

    // WebView2 rejects any entry that is not the top directory of an unpacked extension, and wry then aborts the
    // window. One stray file therefore disables the extensions, so the editor still opens.
    for entry in &entries {
      if !entry.join("manifest.json").is_file() {
        log::error!(
          "Skipping webview extensions, '{}' has no manifest.json and WebView2 would reject it",
          format_path(entry)
        );

        return None;
      }
    }

    (!entries.is_empty()).then_some(directory)
  }

  /// Returns `None`, since this target or profile cannot load browser extensions.
  #[cfg(not(all(debug_assertions, windows)))]
  fn resolve_directory() -> Option<PathBuf> {
    None
  }
}
