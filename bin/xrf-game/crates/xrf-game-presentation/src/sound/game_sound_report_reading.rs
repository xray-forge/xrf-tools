use serde::Serialize;
use xrf_world::{WorldSoundFinding, WorldSoundReport, WorldSoundVoiceReport};

use crate::sound::game_sound_acoustics_reading::GameSoundAcousticsReading;
use crate::sound::game_sound_channel_reading::GameSoundChannelReading;
use crate::sound::game_sound_music_reading::GameSoundMusicReading;
use crate::sound::game_sound_voice_reading::GameSoundVoiceReading;

/// Sound of a view's scene for agents, from [`WorldSoundReport`], with the voices the panel lists.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundReportReading<'a> {
  /// Whether the scene is heard, through its own viewport or another that shows it.
  pub(crate) is_audible: bool,
  /// Position of the listener in engine space, in metres.
  pub(crate) listener_m: [f32; 3],
  /// Game time of day the schedules use.
  pub(crate) time_of_day_ms: u32,
  /// Listed voices, in the panel's order.
  pub(crate) voices: Vec<GameSoundVoiceReading<'a>>,
  pub(crate) music: Option<GameSoundMusicReading<'a>>,
  /// Ambient whose channels play; null while the weather names none.
  pub(crate) ambient: Option<&'a str>,
  pub(crate) channels: Vec<GameSoundChannelReading<'a>>,
  /// Sounds that could not play, with the reason.
  pub(crate) findings: &'a [WorldSoundFinding],
  /// Voices playing on the device, and the engine's limit for them.
  pub(crate) real_voices: u32,
  pub(crate) targets: u32,
  /// Last measured share of the device's period the mixer uses.
  pub(crate) mixer_load: Option<f32>,
  /// Acoustics of the scene; null until the audio has taken it.
  pub(crate) acoustics: Option<GameSoundAcousticsReading<'a>>,
}

impl<'a> GameSoundReportReading<'a> {
  /// Creates the reading of `report` with the listed `voices`.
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
