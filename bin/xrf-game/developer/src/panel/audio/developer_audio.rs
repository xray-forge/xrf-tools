use crate::panel::audio::developer_audio_ask::DeveloperAudioAsk;
use crate::panel::audio::developer_volume::DeveloperVolume;
use crate::panel::developer_answer_age::DeveloperAnswerAge;
use crate::panel::table::developer_table::DeveloperTable;

/// What the audio panel shows, as the game fills it, and what it asked: the volumes as the settings hold them, then from
/// its last read of the level's sound how fresh it is, why nothing shows or why the audio's side is missing, whether and
/// where the level is heard, the voices, the music with its tracks to pick from and the ambient's channels, the mixer
/// and what it refused, and the acoustics. Plain data, no egui type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeveloperAudio {
  /// The master's and each category's volume, as the settings hold them, whether a game runs or not.
  pub volumes: Vec<DeveloperVolume>,
  /// How fresh the read is; none while no game runs.
  pub answer: Option<DeveloperAnswerAge>,
  /// Why no sound shows: no game runs, or the view shows no level; none while a level's does.
  pub absent: Option<String>,
  /// Why the audio's side (gains, walls, the mixer) is missing from what shows; none where the audio answered.
  pub unheard: Option<String>,
  /// Whether the level is heard, where from, and the game time its schedules read, a line each.
  pub listener: Vec<String>,
  /// The voices the level plays, a row each, the loudest first.
  pub voices: DeveloperTable,
  /// How many voices the table leaves out, none where it lists them all.
  pub unlisted: Option<String>,
  /// Where the music stands and which ambient plays, a line each.
  pub music: Vec<String>,
  /// Every music track the level has, to pick one from.
  pub tracks: Vec<String>,
  /// The track picked by hand, none while the level's schedule picks.
  pub chosen: Option<String>,
  /// Why no track can be picked now, none where one can.
  pub music_unavailable: Option<String>,
  /// The ambient's sound channels and how long until each plays next, a row each.
  pub channels: DeveloperTable,
  /// The real voices against the targets, the mixer's load and the gains it plays at, a line each.
  pub mixer: Vec<String>,
  /// What could not play and why, a line each.
  pub refused: Vec<String>,
  /// Whether the acoustics run, the walls they trace, the listener's reverb and what they cost, a line each.
  pub acoustics: Vec<String>,
  asked: Vec<DeveloperAudioAsk>,
}

impl DeveloperAudio {
  /// Keeps `ask` for the game to take.
  pub fn ask(&mut self, ask: DeveloperAudioAsk) {
    self.asked.push(ask);
  }

  /// What the panel asked since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DeveloperAudioAsk> {
    std::mem::take(&mut self.asked)
  }
}
