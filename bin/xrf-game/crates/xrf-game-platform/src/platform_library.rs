#![cfg_attr(
  windows,
  expect(unsafe_code, reason = "answers for SDL's library, whose code runs when it loads")
)]

#[cfg(windows)]
use std::path::PathBuf;

#[cfg(windows)]
use xrf_directories::InstallLayout;
#[cfg(windows)]
use xrf_process::ProcessLibrary;

/// SDL library loader.
///
/// Windows binaries delay-load SDL (`.cargo/config.toml`), so it is loaded by full path instead of the system search
/// path. A later bind by name finds the loaded module.
pub(crate) struct PlatformLibrary;

impl PlatformLibrary {
  /// File name of SDL's library.
  #[cfg(windows)]
  const LIBRARY: &'static str = "SDL3.dll";

  /// Loads SDL from the install's `bin/`, where packaged games ship it and development builds stage it.
  ///
  /// # Errors
  ///
  /// Returns an error with the searched path when the library is missing or fails to load.
  #[cfg(windows)]
  pub(crate) fn load() -> Result<(), String> {
    let library: PathBuf = InstallLayout::locate_executable()
      .and_then(|layout| layout.locate_library(Self::LIBRARY))
      .ok_or_else(|| {
        format!(
          "SDL's library {} is not in the install's {}/: build again, or run `cargo make fetch-sdks` first",
          Self::LIBRARY,
          InstallLayout::BINARIES_DIRECTORY
        )
      })?;

    // SAFETY: the library is the one the install ships in its own `bin/`.
    unsafe { ProcessLibrary::load_linked(&library, c"SDL_Init") }
      .map_err(|error| format!("SDL's library {} does not load: {error}", library.display()))?;
    log::info!("SDL loaded from {}", library.display());

    Ok(())
  }

  /// Does nothing, since SDL is linked from the system.
  #[cfg(not(windows))]
  pub(crate) fn load() -> Result<(), String> {
    Ok(())
  }
}
