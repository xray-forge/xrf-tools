use crate::panel::audio::devtools_audio_request::DevtoolsAudioRequest;
use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::table::devtools_table::DevtoolsTable;

/// Data of the audio panel and the requests it queues. The game fills the audio settings, and the rest from its last
/// sound read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DevtoolsAudio {
  /// Audio settings (volumes and background share), shown even with no game running.
  pub settings: Vec<DevtoolsSetting>,
  /// Age of the read; `None` while no game runs.
  pub answer: Option<DevtoolsAnswerAge>,
  /// Reason there is no sound to show, such as no game or no level, if so.
  pub absent: Option<String>,
  /// Reason the audio's own figures (gains, walls, mixer) are missing, if so.
  pub unheard: Option<String>,
  /// Listener lines: whether the level is heard, the listener's place and the schedules' game time.
  pub listener: Vec<String>,
  /// Playing voices, loudest first.
  pub voices: DevtoolsTable,
  /// Number of voices left out of the table, if any.
  pub unlisted: Option<String>,
  /// Music state and playing ambient, one line each.
  pub music: Vec<String>,
  /// Every music track of the level.
  pub tracks: Vec<String>,
  /// Track picked by hand; `None` while the level's schedule picks.
  pub chosen: Option<String>,
  /// Reason no track can be picked now, if any.
  pub music_unavailable: Option<String>,
  /// Reason the last picked track was refused, shown under the track list until one is accepted.
  pub music_refusal: Option<String>,
  /// Ambient sound channels and time until each plays next.
  pub channels: DevtoolsTable,
  /// Mixer lines: real voices against targets, load and gains.
  pub mixer: Vec<String>,
  /// Sounds that could not play, each with its reason, one per line.
  pub findings: Vec<String>,
  /// Acoustics lines: whether they run, traced walls, listener reverb and cost.
  pub acoustics: Vec<String>,
  asked: Vec<DevtoolsAudioRequest>,
}

impl DevtoolsAudio {
  /// Queues `request` for the game.
  pub fn ask(&mut self, request: DevtoolsAudioRequest) {
    self.asked.push(request);
  }

  /// Takes the panel's requests since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DevtoolsAudioRequest> {
    std::mem::take(&mut self.asked)
  }
}
