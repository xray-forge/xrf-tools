use std::path::PathBuf;

use xrf_audio::{AudioAcoustics, AudioEngineSettings, AudioEvent, AudioOutputChoice, AudioServer};
use xrf_error::XrfResult;
use xrf_level_source::LevelAudio;

use crate::directories::game_resource::GameResource;

/// Game sound: the audio server the shown level plays through on the default output, with Steam Audio acoustics when
/// the library is found and dry otherwise.
pub struct GameSound;

impl GameSound {
  /// Steam Audio library location.
  const ACOUSTICS: GameResource = GameResource {
    packaged: "resources/audio/steam-audio",
    checkout: concat!(env!("CARGO_MANIFEST_DIR"), "/../../.sdks/steam-audio"),
  };

  /// Starts the audio server; without an output device it plays to nothing instead of failing.
  ///
  /// # Errors
  ///
  /// Returns an error when the server threads cannot be started.
  pub fn start() -> XrfResult<LevelAudio> {
    // A folder holding no Steam Audio loads the acoustics dry.
    let acoustics: PathBuf = Self::ACOUSTICS
      .locate()
      .unwrap_or_else(|| PathBuf::from(Self::ACOUSTICS.checkout));
    let server: AudioServer = AudioServer::start(
      AudioEngineSettings::default(),
      AudioOutputChoice::default(),
      AudioAcoustics::load(&acoustics),
      |_: AudioEvent| {},
    )?;

    Ok(LevelAudio::new(server))
  }
}
