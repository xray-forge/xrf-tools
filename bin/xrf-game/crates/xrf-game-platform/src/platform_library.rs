#![cfg_attr(
  windows,
  expect(
    unsafe_code,
    reason = "loads SDL's library by its path, which the delay-load helper then binds by name"
  )
)]

#[cfg(windows)]
use std::path::{Path, PathBuf};

/// SDL library loader. Windows binaries delay-load it (`.cargo/config.toml`), so it is loaded by full path rather than
/// the system search path.
pub(crate) struct PlatformLibrary;

impl PlatformLibrary {
  /// Library file name on Windows.
  #[cfg(windows)]
  const FILE: &'static str = "SDL3.dll";

  /// Checkout location where `cargo make fetch-sdks` places the library for development builds.
  #[cfg(windows)]
  const CHECKOUT: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../.sdks/sdl3");

  /// Loads SDL from beside the executable, as packaged games ship it, else from the checkout.
  ///
  /// # Errors
  ///
  /// Returns where the library was looked for, or why it fails to load.
  #[cfg(windows)]
  pub(crate) fn load() -> Result<(), String> {
    let library: PathBuf = Self::locate().ok_or_else(|| {
      format!(
        "SDL's library {} is neither beside the executable nor in {}: run `cargo make fetch-sdks`",
        Self::FILE,
        Self::CHECKOUT
      )
    })?;

    Self::load_file(&library)?;
    log::info!("SDL loaded from {}", library.display());

    Ok(())
  }

  /// Does nothing; SDL is linked from the system.
  #[cfg(not(windows))]
  pub(crate) fn load() -> Result<(), String> {
    Ok(())
  }

  /// Finds the library beside the executable, then in the checkout.
  #[cfg(windows)]
  fn locate() -> Option<PathBuf> {
    let beside: Option<PathBuf> = std::env::current_exe()
      .ok()
      .and_then(|executable| executable.parent().map(|directory| directory.join(Self::FILE)));

    beside
      .into_iter()
      .chain([Path::new(Self::CHECKOUT).join(Self::FILE)])
      .find(|file| file.is_file())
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
