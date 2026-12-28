use std::path::Path;
use std::sync::Arc;

use xrf_directories::InstallLayout;

#[cfg(feature = "steam-audio")]
use crate::acoustics::steam::steam_audio::SteamAudio;

/// Acoustics on Steam Audio, which places every voice, occludes it through the scene's walls and adds reverb. Clones
/// share one library.
///
/// Without Steam Audio built in or loaded, or with another version than this build binds, sound plays dry, with one
/// distance curve and panning, and [`Self::get_failure`] says why.
#[derive(Clone)]
pub struct AudioAcoustics {
  state: Arc<AcousticsState>,
}

enum AcousticsState {
  Dry(String),
  #[cfg(feature = "steam-audio")]
  Steam(SteamAudio),
}

impl AudioAcoustics {
  /// File name of the Steam Audio library on this platform.
  pub const LIBRARY: &'static str = if cfg!(windows) {
    "phonon.dll"
  } else if cfg!(target_os = "macos") {
    "libphonon.dylib"
  } else {
    "libphonon.so"
  };

  /// Loads Steam Audio from the `bin/` directory of the install `layout`, or returns dry acoustics with the reason.
  pub fn load_installed(layout: Option<&InstallLayout>) -> Self {
    match layout.and_then(|layout| layout.locate_library(Self::LIBRARY)) {
      Some(library) => Self::load(library.parent().unwrap_or(&library)),
      None => {
        let reason: String = format!(
          "Steam Audio's {} is not in the install's {}/",
          Self::LIBRARY,
          InstallLayout::BINARIES_DIRECTORY
        );

        log::warn!("Sound plays dry: {reason}");

        Self::dry(reason)
      }
    }
  }

  /// Loads Steam Audio from `directory`, which holds [`Self::LIBRARY`], or returns dry acoustics with the reason.
  ///
  /// Loading runs the library's code, so `directory` must be the application's own.
  pub(crate) fn load(directory: &Path) -> Self {
    #[cfg(feature = "steam-audio")]
    let state: AcousticsState = match SteamAudio::load(directory) {
      Ok(steam) => {
        log::info!("Acoustics run on Steam Audio from {}", directory.display());

        AcousticsState::Steam(steam)
      }
      Err(reason) => {
        log::warn!("Sound plays dry: {reason}");

        AcousticsState::Dry(reason)
      }
    };

    #[cfg(not(feature = "steam-audio"))]
    let state: AcousticsState = {
      let _ = directory;

      AcousticsState::Dry(String::from("This build has no Steam Audio"))
    };

    Self { state: Arc::new(state) }
  }

  /// Creates dry acoustics, with `reason` as their failure.
  pub fn dry(reason: impl Into<String>) -> Self {
    Self {
      state: Arc::new(AcousticsState::Dry(reason.into())),
    }
  }

  pub fn is_running(&self) -> bool {
    self.get_failure().is_none()
  }

  /// Returns why sound plays dry, or `None` while the acoustics run.
  pub fn get_failure(&self) -> Option<&str> {
    match self.state.as_ref() {
      AcousticsState::Dry(reason) => Some(reason),
      #[cfg(feature = "steam-audio")]
      AcousticsState::Steam(_) => None,
    }
  }

  #[cfg(feature = "steam-audio")]
  pub(crate) fn get_steam(&self) -> Option<&SteamAudio> {
    match self.state.as_ref() {
      AcousticsState::Dry(_) => None,
      AcousticsState::Steam(steam) => Some(steam),
    }
  }
}

impl Default for AudioAcoustics {
  fn default() -> Self {
    Self::dry("No acoustics were asked for")
  }
}

impl std::fmt::Debug for AudioAcoustics {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self.get_failure() {
      Some(reason) => write!(formatter, "AudioAcoustics::Dry({reason:?})"),
      None => write!(formatter, "AudioAcoustics::Steam"),
    }
  }
}
