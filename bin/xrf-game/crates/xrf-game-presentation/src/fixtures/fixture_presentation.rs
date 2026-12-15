use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use xrf_audio::{AudioEngineParts, AudioEngineSettings, AudioEvent, AudioServer};
use xrf_error::XrfResult;
use xrf_game_overlay::OverlayViewClick;
use xrf_game_platform::{PlatformEvent, PlatformEventKind};
use xrf_renderer_contract::{RenderCapture, RenderMemoryReport, RenderPick};
use xrf_world::{WorldMusicCommand, WorldSceneSound, WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition};

use crate::render::game_memory_view::GameMemoryView;
use crate::render::game_pick_view::GamePickView;
use crate::sound::game_sound_view::GameSoundView;
use crate::weather::game_weather_view::GameWeatherView;

/// View double that plays and reports no weather, picks nothing, reads no memory and shows no level to hear.
pub struct StubView;

impl GameWeatherView for StubView {
  fn play_weather(&self, _: WorldWeatherPlay, _: WorldWeatherTransition) {}

  fn play_weather_effect(&self, _: Option<&str>) {}

  fn get_weather_report(&self) -> Option<WorldWeatherReport> {
    None
  }
}

impl GamePickView for StubView {
  fn pick(&self, _: OverlayViewClick) -> Receiver<XrfResult<RenderPick>> {
    let (reply, answer) = mpsc::channel();

    // The receiver holds the answer whatever becomes of the sender.
    let _ = reply.send(Ok(RenderPick { frame: 0, hit: None }));

    answer
  }
}

impl GameMemoryView for StubView {
  fn describe_memory(&self) -> Receiver<Option<RenderMemoryReport>> {
    let (reply, answer) = mpsc::channel();

    // The receiver holds the answer whatever becomes of the sender.
    let _ = reply.send(None);

    answer
  }
}

impl GameSoundView for StubView {
  fn report_sound(&self) -> Option<WorldSceneSound> {
    None
  }

  fn play_music(&self, _: &WorldMusicCommand) -> bool {
    false
  }
}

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

/// Creates a window event of `kind` 7 ms into the run.
pub fn window_event(kind: PlatformEventKind) -> PlatformEvent {
  PlatformEvent {
    at: Duration::from_millis(7),
    kind,
  }
}

/// Returns `micros` microseconds.
pub fn micros(micros: u64) -> Duration {
  Duration::from_micros(micros)
}

/// Returns `list` as owned names.
pub fn names(list: &[&str]) -> Vec<String> {
  list.iter().map(|name| String::from(*name)).collect()
}

/// Creates a `width` by `height` frame readback with red as column and green as row, as the renderer answers it.
pub fn screenshot_frame(width: u32, height: u32) -> RenderCapture {
  RenderCapture {
    width,
    height,
    pixels: (0..height)
      .flat_map(|row| (0..width).flat_map(move |column| [column as u8, row as u8, 128, 255]))
      .collect(),
    frame: 42,
  }
}
