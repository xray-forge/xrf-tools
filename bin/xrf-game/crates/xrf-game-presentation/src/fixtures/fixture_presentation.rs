use std::fs;
use std::path::PathBuf;

use xrf_audio::{AudioEngineParts, AudioEngineSettings, AudioEvent, AudioServer};

/// Creates an audio server playing to no device, its control thread answering as in the game.
pub fn silent_audio() -> AudioServer {
  let AudioEngineParts { engine, .. } = AudioEngineParts::new(AudioEngineSettings::default());

  AudioServer::start_on(engine, None, |_: AudioEvent| {}).expect("the audio control starts")
}

/// Returns an emptied directory for test `name` under the system temporary directory.
pub fn temporary_directory(name: &str) -> PathBuf {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-game-{name}-{}", std::process::id()));
  let _ = fs::remove_dir_all(&directory);

  directory
}
