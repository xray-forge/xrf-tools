use serde::{Deserialize, Serialize};

use crate::contract::sound::report::world_sound_acoustics_report::WorldSoundAcousticsReport;
use crate::contract::sound::report::world_sound_channel_report::WorldSoundChannelReport;
use crate::contract::sound::report::world_sound_finding::WorldSoundFinding;
use crate::contract::sound::report::world_sound_music_report::WorldSoundMusicReport;
use crate::contract::sound::report::world_sound_voice_report::WorldSoundVoiceReport;

/// Sound of a viewport's scene: its voices, music, ambient channels, and the sounds that could not play.
///
/// The world fills in what it schedules; the host's audio fills in the gains and its own findings.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSoundReport {
  /// Whether the scene is heard, through its viewport or another one showing it.
  pub is_audible: bool,
  /// Listener position in engine space.
  pub listener: [f32; 3],
  /// Game time of day used by the schedules, in milliseconds.
  pub game_time: u32,
  pub voices: Vec<WorldSoundVoiceReport>,
  pub music: Option<WorldSoundMusicReport>,
  /// Ambient whose channels play; `None` when the weather names none.
  pub ambient: Option<String>,
  pub channels: Vec<WorldSoundChannelReport>,
  /// Sounds that could not play, with their reasons.
  pub findings: Vec<WorldSoundFinding>,
  /// Voices playing on the device, and the engine's target count for them.
  pub real_voices: u32,
  pub targets: u32,
  /// Last measured share of the device period used by the mixer.
  pub mixer_load: Option<f32>,
  /// Effect of the host's acoustics on the scene; `None` until the audio has taken it.
  pub acoustics: Option<WorldSoundAcousticsReport>,
}
