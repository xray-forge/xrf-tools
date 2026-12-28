#![expect(
  unsafe_code,
  reason = "answers for Steam Audio's library, whose code runs when it loads"
)]

use std::path::{Path, PathBuf};

use xrf_process::ProcessLibrary;

use crate::acoustics::audio_acoustics::AudioAcoustics;

/// Loader of the lazily linked Steam Audio library.
///
/// On Windows the library is delay-loaded, so loading it from its directory first binds every later call to it.
/// Elsewhere it is loaded at start from the executable's search paths, weakly by the game and the editor on macOS, and
/// only checked here.
pub(crate) struct SteamLibrary;

impl SteamLibrary {
  /// Makes the library in `directory`, the application's own, callable, or returns why it cannot.
  pub(crate) fn load(directory: &Path) -> Result<(), String> {
    let library: PathBuf = directory.join(AudioAcoustics::LIBRARY);

    if !library.is_file() {
      return Err(format!("Steam Audio's library is not at {}", library.display()));
    }

    // SAFETY: `directory` is the application's own: outside this crate only an install's layout names it.
    unsafe { ProcessLibrary::load_linked(&library, c"iplContextCreate") }
      .map_err(|error| format!("Steam Audio's library {} does not load: {error}", library.display()))
  }
}
