use xrf_audio::{AudioAcoustics, AudioEngineSettings, AudioEvent, AudioOutputChoice, AudioServer};
use xrf_directories::InstallLayout;
use xrf_error::XrfResult;
use xrf_level_presentation::LevelAudio;

/// Game sound: the audio server the shown level plays through on the default output, with Steam Audio acoustics when
/// the library is found and dry otherwise.
pub(crate) struct GameSound;

impl GameSound {
  /// Starts the audio server; without an output device it plays to nothing instead of failing.
  ///
  /// # Errors
  ///
  /// Returns an error when the server threads cannot be started.
  pub(crate) fn start() -> XrfResult<LevelAudio> {
    let server: AudioServer = AudioServer::start(
      AudioEngineSettings::default(),
      AudioOutputChoice::default(),
      AudioAcoustics::load_installed(InstallLayout::locate_executable().as_ref()),
      |_: AudioEvent| {},
    )?;

    Ok(LevelAudio::new(server))
  }
}
