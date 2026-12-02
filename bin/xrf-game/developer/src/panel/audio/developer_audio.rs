use crate::panel::audio::developer_audio_request::DeveloperAudioRequest;
use crate::panel::audio::developer_volume::DeveloperVolume;
use crate::panel::developer_answer_age::DeveloperAnswerAge;
use crate::panel::table::developer_table::DeveloperTable;

/// Audio panel data filled by the game, plus its requests: settings volumes, then from the last sound read its
/// freshness, absence reasons, listener, voices, music and selectable tracks, ambient channels, mixer and findings, and
/// acoustics. Plain data without egui types.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeveloperAudio {
  /// Master and category volumes from settings, with or without a running game.
  pub volumes: Vec<DeveloperVolume>,
  /// Read freshness; `None` while no game runs.
  pub answer: Option<DeveloperAnswerAge>,
  /// Reason no sound shows, such as no game or no level; `None` when a level's sound shows.
  pub absent: Option<String>,
  /// Reason the audio side (gains, walls, mixer) is missing; `None` when the audio answered.
  pub unheard: Option<String>,
  /// Listener lines: whether the level is heard, from where, and the schedules' game time.
  pub listener: Vec<String>,
  /// Playing voices, loudest first.
  pub voices: DeveloperTable,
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
  /// Ambient sound channels and time until each plays next.
  pub channels: DeveloperTable,
  /// Mixer lines: real voices against targets, load and gains.
  pub mixer: Vec<String>,
  /// Sounds that could not play and why, one line each.
  pub findings: Vec<String>,
  /// Acoustics lines: whether they run, traced walls, listener reverb and cost.
  pub acoustics: Vec<String>,
  asked: Vec<DeveloperAudioRequest>,
}

impl DeveloperAudio {
  /// Queues `ask` for the game.
  pub fn ask(&mut self, ask: DeveloperAudioRequest) {
    self.asked.push(ask);
  }

  /// Takes the panel's requests since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DeveloperAudioRequest> {
    std::mem::take(&mut self.asked)
  }
}
