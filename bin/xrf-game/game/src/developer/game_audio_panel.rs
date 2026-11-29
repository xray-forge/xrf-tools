use std::cmp::Ordering;
use std::time::Duration;

use xrf_game_developer::{
  DeveloperAnswerAge, DeveloperAudio, DeveloperAudioPanel, DeveloperPanel, DeveloperTable, DeveloperTableColumn,
};
use xrf_world::{
  WorldSoundAcousticsReport, WorldSoundCategory, WorldSoundChannelReport, WorldSoundKind, WorldSoundMusicReport,
  WorldSoundRefusal, WorldSoundReport, WorldSoundVoiceReport,
};

use crate::console::game_console_state::GameConsoleState;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::developer::game_panel_source::GamePanelSource;
use crate::sound::game_sound_heard::GameSoundHeard;
use crate::sound::game_sound_read::GameSoundRead;
use crate::time::game_clock::GameClock;

/// The game's side of the audio panel: its read of the level's sound, made four times a second at most and only while
/// the panel is open, and the panel's lines and tables made from each: whether and where the level is heard, the
/// voices loudest first, the music and the ambient's channels, the mixer and what it refused, and the acoustics.
pub(crate) struct GameAudioPanel {
  view: DeveloperAudioPanel,
  read: GameSoundRead,
}

impl Default for GameAudioPanel {
  fn default() -> Self {
    Self {
      view: DeveloperAudioPanel::default(),
      read: GameSoundRead::every(Self::PERIOD),
    }
  }
}

impl GameAudioPanel {
  /// How long after one read the next may be made: four times a second, as the other panels read.
  const PERIOD: Duration = Duration::from_millis(250);

  /// How many voices the table lists at most, the quieter left out.
  const VOICES: usize = 50;

  /// Why nothing shows while no game runs.
  const NO_GAME: &'static str = GameConsoleState::NO_GAME;

  /// Why nothing shows while the view shows no level.
  const NO_LEVEL: &'static str = "No level shown: nothing is heard";

  pub(crate) fn get_view_mut(&mut self) -> &mut DeveloperAudioPanel {
    &mut self.view
  }

  /// Shows what `heard` found in `audio`: the report's lines and tables, or why there are none.
  fn show_heard(audio: &mut DeveloperAudio, heard: &GameSoundHeard) {
    let Some(report) = &heard.report else {
      *audio = DeveloperAudio {
        absent: Some(String::from(Self::NO_LEVEL)),
        ..DeveloperAudio::default()
      };

      return;
    };

    // How fresh the read is, `fill` sets each build after this.
    *audio = DeveloperAudio {
      unheard: heard.unheard.clone(),
      listener: Self::create_listener(report),
      voices: Self::create_voices(&report.voices),
      unlisted: (report.voices.len() > Self::VOICES)
        .then(|| format!("{} quieter voices not listed", report.voices.len() - Self::VOICES)),
      music: Self::create_music(report.music.as_ref(), report.ambient.as_deref()),
      channels: Self::create_channels(&report.channels),
      mixer: Self::create_mixer(report),
      refused: report.refused.iter().map(Self::describe_refusal).collect(),
      acoustics: report.acoustics.as_ref().map_or_else(Vec::new, Self::create_acoustics),
      ..DeveloperAudio::default()
    };
  }

  /// Whether the level is heard, where from, and the game time its schedules read.
  fn create_listener(report: &WorldSoundReport) -> Vec<String> {
    let [x, y, z] = report.listener;

    vec![
      String::from(if report.is_audible {
        "Heard from this view"
      } else {
        "Not heard: another view listens"
      }),
      format!("Listener at x {x:.1} y {y:.1} z {z:.1}"),
      format!(
        "Game time {} the schedules read",
        GameClock::format_time_of_day(report.game_time as f32 / 1000.0)
      ),
    ]
  }

  /// The voices a row each, the loudest first, those the audio has not heard yet after, equals nearest first, then by
  /// id; at most [`Self::VOICES`].
  fn create_voices(voices: &[WorldSoundVoiceReport]) -> DeveloperTable {
    let mut table: DeveloperTable = DeveloperTable::new(vec![
      DeveloperTableColumn::text("sound"),
      DeveloperTableColumn::text("kind"),
      DeveloperTableColumn::text("category"),
      DeveloperTableColumn::number("m"),
      DeveloperTableColumn::number("gain"),
      DeveloperTableColumn::number("occl"),
      DeveloperTableColumn::text("through"),
      DeveloperTableColumn::text("voice"),
      DeveloperTableColumn::text("read"),
    ]);
    let mut sorted: Vec<&WorldSoundVoiceReport> = voices.iter().collect();

    sorted.sort_by(|left, right| Self::compare_voices(left, right));

    for voice in sorted.into_iter().take(Self::VOICES) {
      let fraction = |value: Option<f32>| value.map_or_else(|| String::from("-"), |value| format!("{value:.2}"));

      table.push(vec![
        voice.sound.clone(),
        String::from(Self::name_kind(voice.kind)),
        String::from(Self::name_category(voice.category)),
        voice
          .distance
          .map_or_else(|| String::from("2d"), |distance| format!("{distance:.1}")),
        fraction(voice.gain),
        fraction(voice.occlusion),
        voice.transmission.map_or_else(
          || String::from("-"),
          |[low, mid, high]| format!("{low:.2} {mid:.2} {high:.2}"),
        ),
        String::from(match (voice.gain, voice.is_real) {
          (None, _) => "-",
          (Some(_), true) => "real",
          (Some(_), false) => "virtual",
        }),
        String::from(if voice.is_loading { "loading" } else { "" }),
      ]);
    }

    table
  }

  /// The louder first, one the audio has not heard after one it has; equals the nearer first, a 2D sound at the
  /// listener nearest; then by id, so the rows hold still between reads.
  fn compare_voices(left: &WorldSoundVoiceReport, right: &WorldSoundVoiceReport) -> Ordering {
    let gain = |voice: &WorldSoundVoiceReport| voice.gain.unwrap_or(f32::NEG_INFINITY);
    let distance = |voice: &WorldSoundVoiceReport| voice.distance.unwrap_or(0.0);

    gain(right)
      .total_cmp(&gain(left))
      .then_with(|| distance(left).total_cmp(&distance(right)))
      .then_with(|| left.id.cmp(&right.id))
  }

  /// Where the music stands, then which ambient plays.
  fn create_music(music: Option<&WorldSoundMusicReport>, ambient: Option<&str>) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();

    match music {
      None => lines.push(String::from("No music: the level schedules none")),
      Some(music) => {
        lines.push(match &music.track {
          Some(track) => format!(
            "Track {track} at {} of {}",
            Self::format_minutes(music.position),
            Self::format_minutes(music.length)
          ),
          None => format!("Between tracks: the next picked in {:.0} s", music.wait.as_secs_f32()),
        });
        lines.push(music.chosen.as_ref().map_or_else(
          || format!("Picked by the schedule from {} tracks", music.tracks.len()),
          |chosen| format!("Chosen by hand: {chosen}, of {} tracks", music.tracks.len()),
        ));
      }
    }

    lines.push(ambient.map_or_else(
      || String::from("No ambient: the weather names none"),
      |ambient| format!("Ambient {ambient}"),
    ));

    lines
  }

  /// The ambient's channels a row each, in the report's order.
  fn create_channels(channels: &[WorldSoundChannelReport]) -> DeveloperTable {
    let mut table: DeveloperTable = DeveloperTable::new(vec![
      DeveloperTableColumn::text("channel"),
      DeveloperTableColumn::number("next s"),
    ]);

    for channel in channels {
      table.push(vec![
        channel.channel.clone(),
        format!("{:.1}", channel.wait.as_secs_f32()),
      ]);
    }

    table
  }

  /// The real voices against the engine's targets and the mixer's load, as the audio last told them; nothing before it
  /// did.
  fn create_mixer(report: &WorldSoundReport) -> Vec<String> {
    let Some(load) = report.mixer_load else {
      return Vec::new();
    };

    vec![
      format!("Real voices {} of {} targets", report.real_voices, report.targets),
      format!("Mixer load {:.1}% of the device's period", load * 100.0),
    ]
  }

  /// A sound that could not play, what would have played it where known, and why.
  fn describe_refusal(refusal: &WorldSoundRefusal) -> String {
    match refusal.kind {
      Some(kind) => format!("{} ({}): {}", refusal.sound, Self::name_kind(kind), refusal.reason),
      None => format!("{}: {}", refusal.sound, refusal.reason),
    }
  }

  /// Whether the acoustics run or why the scene plays dry, the walls they trace, the listener's reverb and their costs.
  fn create_acoustics(acoustics: &WorldSoundAcousticsReport) -> Vec<String> {
    let [low, mid, high] = acoustics.reverb_times;
    let mut lines: Vec<String> = vec![acoustics.failure.as_ref().map_or_else(
      || String::from("The acoustics run"),
      |failure| format!("Dry: {failure}"),
    )];

    lines.push(acoustics.triangles.map_or_else(
      || String::from("Walls: none traced yet"),
      |triangles| format!("Walls: {triangles} triangles"),
    ));

    if let Some(failure) = &acoustics.geometry_failure {
      lines.push(format!("The walls shape nothing: {failure}"));
    }

    lines.push(format!(
      "Reverb {low:.2} {mid:.2} {high:.2} s below 800 Hz, to 8 kHz and above"
    ));
    lines.push(format!(
      "Walls built in {:.1} ms; last direct {:.2} ms, reflections {:.2} ms",
      acoustics.build_ms, acoustics.direct_ms, acoustics.reflections_ms
    ));

    lines
  }

  /// `length` as a clock shows it, `m:ss`.
  fn format_minutes(length: Duration) -> String {
    let seconds: u64 = length.as_secs();

    format!("{}:{:02}", seconds / 60, seconds % 60)
  }

  /// What plays a sound, as the table names it.
  fn name_kind(kind: WorldSoundKind) -> &'static str {
    match kind {
      WorldSoundKind::Static => "static",
      WorldSoundKind::Music => "music",
      WorldSoundKind::Channel => "channel",
      WorldSoundKind::AmbientEffect => "ambient effect",
      WorldSoundKind::Rain => "rain",
      WorldSoundKind::Thunder => "thunder",
      WorldSoundKind::Anomaly => "anomaly",
      WorldSoundKind::Campfire => "campfire",
      WorldSoundKind::Footstep => "footstep",
    }
  }

  /// The volume a sound is heard at, as the table names it.
  fn name_category(category: WorldSoundCategory) -> &'static str {
    match category {
      WorldSoundCategory::Music => "music",
      WorldSoundCategory::Ambience => "ambience",
      WorldSoundCategory::World => "world",
    }
  }
}

impl GamePanelSource for GameAudioPanel {
  fn lend_view(&mut self) -> &mut dyn DeveloperPanel {
    self.get_view_mut()
  }

  /// Fills the panel at the lent clock: reads the level's sound and how the running game's audio hears it once due,
  /// shows each read as it is made, and tells how fresh what it shows is; nothing is read while no game runs.
  fn fill(&mut self, lent: &GamePanelLent<'_>) {
    let audio: &mut DeveloperAudio = self.view.get_audio_mut();
    let Some(server) = lent.audio else {
      *audio = DeveloperAudio {
        absent: Some(String::from(Self::NO_GAME)),
        ..DeveloperAudio::default()
      };

      return;
    };

    if self.read.read_if_due(lent.sound_view, server, lent.now) {
      Self::show_heard(audio, self.read.get_heard());
    }

    audio.answer = self
      .read
      .get_age(lent.now)
      .map(|age| DeveloperAnswerAge::Answered { age });
  }
}
