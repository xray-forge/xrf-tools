#![cfg_attr(
  windows,
  expect(
    unsafe_code,
    reason = "loads SDL's library by its path, which the delay-load helper then binds by name"
  )
)]

#[cfg(windows)]
use std::path::{Path, PathBuf};

#[cfg(windows)]
use xrf_directories::InstallLayout;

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

    Self::load_file(&library)?;
    log::info!("SDL loaded from {}", library.display());

    Ok(())
  }

  /// Does nothing, since SDL is linked from the system.
  #[cfg(not(windows))]
  pub(crate) fn load() -> Result<(), String> {
    Ok(())
  }

  #[cfg(windows)]
  fn load_file(library: &Path) -> Result<(), String> {
    use windows::Win32::System::LibraryLoader::{LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};
    use windows::core::HSTRING;

    // SAFETY: the name is an owned wide string the call reads only during it; the module stays loaded for the process's
    // life, as the delay-load helper then binds every call into it by its name.
    unsafe { LoadLibraryExW(&HSTRING::from(library.as_os_str()), None, LOAD_WITH_ALTERED_SEARCH_PATH) }
      .map(|_| ())
      .map_err(|error| format!("SDL's library {} does not load: {error}", library.display()))
  }
}
