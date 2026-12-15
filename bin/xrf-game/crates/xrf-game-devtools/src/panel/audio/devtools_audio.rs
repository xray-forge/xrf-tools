use crate::panel::audio::devtools_audio_request::DevtoolsAudioRequest;
use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::table::devtools_table::DevtoolsTable;

/// Audio panel data filled by the game, plus its requests: audio settings, then from the last sound read its
/// freshness, absence reasons, listener, voices, music and selectable tracks, ambient channels, mixer and findings, and
/// acoustics. Plain data without egui types.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DevtoolsAudio {
  /// Audio settings, the volumes and the background share, each with what it takes, with or without a running game.
  pub settings: Vec<DevtoolsSetting>,
  /// Read freshness; `None` while no game runs.
  pub answer: Option<DevtoolsAnswerAge>,
  /// Reason no sound shows, such as no game or no level; `None` when a level's sound shows.
  pub absent: Option<String>,
  /// Reason the audio side (gains, walls, mixer) is missing; `None` when the audio answered.
  pub unheard: Option<String>,
  /// Listener lines: whether the level is heard, from where, and the schedules' game time.
  pub listener: Vec<String>,
  /// Playing voices, loudest first.
  pub voices: DevtoolsTable,
  /// Count of voices left out of the table, if any.
  pub unlisted: Option<String>,
  /// Music state and playing ambient, one line each.
  pub music: Vec<String>,
  /// Every level music track, for picking.
  pub tracks: Vec<String>,
  /// Manually picked track; `None` while the level schedule picks.
  pub chosen: Option<String>,
  /// Reason no track can be picked now, if any.
  pub music_unavailable: Option<String>,
  /// Why the last track picked was refused as given, shown under the track list until one is taken.
  pub music_refusal: Option<String>,
  /// Ambient sound channels and time until each plays next.
  pub channels: DevtoolsTable,
  /// Mixer lines: real voices against targets, load and gains.
  pub mixer: Vec<String>,
  /// Sounds that could not play and why, one line each.
  pub findings: Vec<String>,
  /// Acoustics lines: whether they run, traced walls, listener reverb and cost.
  pub acoustics: Vec<String>,
  asked: Vec<DevtoolsAudioRequest>,
}

impl DevtoolsAudio {
  /// Queues `ask` for the game.
  pub fn ask(&mut self, ask: DevtoolsAudioRequest) {
    self.asked.push(ask);
  }

  /// Takes the panel's requests since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DevtoolsAudioRequest> {
    std::mem::take(&mut self.asked)
  }
}
