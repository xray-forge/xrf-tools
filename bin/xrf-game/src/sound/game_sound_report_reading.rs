use serde::Serialize;
use xrf_world::{WorldSoundFinding, WorldSoundReport, WorldSoundVoiceReport};

use crate::sound::game_sound_acoustics_reading::GameSoundAcousticsReading;
use crate::sound::game_sound_channel_reading::GameSoundChannelReading;
use crate::sound::game_sound_music_reading::GameSoundMusicReading;
use crate::sound::game_sound_voice_reading::GameSoundVoiceReading;

/// What a view's scene plays as agents read it, every place and time named with its unit, as [`WorldSoundReport`]
/// keeps them, with the voices the panel lists.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundReportReading<'a> {
  /// Whether the scene is heard: its viewport, or another showing it, is the one listening.
  pub is_audible: bool,
  /// Where it is heard from, in engine space metres.
  pub listener_m: [f32; 3],
  /// Game time of day the schedules read.
  pub time_of_day_ms: u32,
  /// The voices listed, in the panel's order.
  pub voices: Vec<GameSoundVoiceReading<'a>>,
  pub music: Option<GameSoundMusicReading<'a>>,
  /// The ambient whose channels play; null while the weather names none.
  pub ambient: Option<&'a str>,
  pub channels: Vec<GameSoundChannelReading<'a>>,
  /// The sounds it could not play, and why.
  pub findings: &'a [WorldSoundFinding],
  /// Voices realized on the device, and the engine's targets for them.
  pub real_voices: u32,
  pub targets: u32,
  /// The mixer's share of the device's period as last measured, a ratio.
  pub mixer_load: Option<f32>,
  /// How the host's acoustics shape the scene; null until the audio has taken it.
  pub acoustics: Option<GameSoundAcousticsReading<'a>>,
}

impl<'a> GameSoundReportReading<'a> {
  /// Creates the reading of `report` listing `voices`.
  pub(crate) fn of(report: &'a WorldSoundReport, voices: Vec<&'a WorldSoundVoiceReport>) -> Self {
    Self {
      is_audible: report.is_audible,
      listener_m: report.listener,
      time_of_day_ms: report.game_time,
      voices: voices.into_iter().map(GameSoundVoiceReading::of).collect(),
      music: report.music.as_ref().map(GameSoundMusicReading::of),
      ambient: report.ambient.as_deref(),
      channels: report.channels.iter().map(GameSoundChannelReading::of).collect(),
      findings: &report.findings,
      real_voices: report.real_voices,
      targets: report.targets,
      mixer_load: report.mixer_load,
      acoustics: report.acoustics.as_ref().map(GameSoundAcousticsReading::of),
    }
  }
}
