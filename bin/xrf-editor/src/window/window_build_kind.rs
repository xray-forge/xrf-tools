use tauri::image::Image;
use tauri::webview::WebviewWindowBuilder;
use tauri::{Manager, Runtime, include_image};
use xrf_build_info::BuildKind;

/// Build kind of the application, shown by its main window.
pub(super) struct WindowBuildKind;

impl WindowBuildKind {
  /// Sets the window's icon for `kind`, and exposes `kind` to the document before any of its scripts run.
  ///
  /// # Errors
  ///
  /// Returns an error when the icon cannot be set.
  pub(super) fn apply<'a, R: Runtime, M: Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
    kind: BuildKind,
  ) -> tauri::Result<WebviewWindowBuilder<'a, R, M>> {
    let builder: WebviewWindowBuilder<'a, R, M> = builder.initialization_script(Self::get_script(kind));

    match Self::resolve_icon(kind) {
      Some(icon) => builder.icon(icon),
      None => Ok(builder),
    }
  }

  /// Returns the script that defines `window.__XRF_BUILD_KIND__` as `kind`.
  pub(super) fn get_script(kind: BuildKind) -> String {
    format!(
      "Object.defineProperty(window, \"__XRF_BUILD_KIND__\", {{ value: \"{}\" }});",
      kind.as_str()
    )
  }

  /// Returns the running window's icon for `kind`, or `None` for the icon the configuration embeds.
  ///
  /// Tauri embeds the first entry of an ICO, which these icons keep at 48 px. A PNG is used where there is no ICO.
  fn resolve_icon(kind: BuildKind) -> Option<Image<'static>> {
    match kind {
      BuildKind::Optimized => None,
      #[cfg(windows)]
      BuildKind::Development => Some(include_image!("icons/development/icon.ico")),
      #[cfg(windows)]
      BuildKind::Local => Some(include_image!("icons/local/icon.ico")),
      #[cfg(not(windows))]
      BuildKind::Development => Some(include_image!("icons/development/32x32.png")),
      #[cfg(not(windows))]
      BuildKind::Local => Some(include_image!("icons/local/32x32.png")),
    }
  }
}
