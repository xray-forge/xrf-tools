use std::time::Duration;

use xrf_audio::{AudioBus, AudioGains};
use xrf_game_devtools::{
  DevtoolsAnswerAge, DevtoolsAudio, DevtoolsAudioPanel, DevtoolsAudioRequest, DevtoolsPanel, DevtoolsSetting,
  DevtoolsTable, DevtoolsTableColumn,
};
use xrf_game_settings::{GameAudioSettings, GameSettingsGroup, GameSettingsStore};
use xrf_game_state::GameClock;
use xrf_world::{
  WorldSoundAcousticsReport, WorldSoundCategory, WorldSoundChannelReport, WorldSoundFinding, WorldSoundKind,
  WorldSoundMusicReport, WorldSoundReport, WorldSoundVoiceReport,
};

use crate::console::commands::music::game_music_set_command::GameMusicSetCommand;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::game_console_state::GameConsoleState;
use crate::sound::game_music_report_text::GameMusicReportText;
use crate::sound::game_sound_heard::GameSoundHeard;
use crate::sound::game_sound_read::GameSoundRead;
use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::devtools::game_panel_settings::GamePanelSettings;
use crate::tools::devtools::game_panel_source::GamePanelSource;

/// Game side of the audio panel: the audio settings drawn as their schema describes each and set as the console sets
/// them, and level sound reads at most four times a second while open. Reads become lines and tables: listener, voices
/// loudest first, music, ambient channels, mixer and acoustics.
pub(crate) struct GameAudioPanel {
  view: DevtoolsAudioPanel,
  read: GameSoundRead,
  /// Audio settings last handed over, so the list rebuilds only on change.
  shown: Option<GameAudioSettings>,
}

impl Default for GameAudioPanel {
  fn default() -> Self {
    Self {
      view: DevtoolsAudioPanel::default(),
      read: GameSoundRead::every(Self::PERIOD),
      shown: None,
    }
  }
}

impl GameAudioPanel {
  /// Minimum gap between reads: four a second.
  const PERIOD: Duration = Duration::from_millis(250);

  /// Maximum voices listed; quieter ones are left out.
  pub(crate) const VOICES: usize = 50;

  /// Message shown without a game.
  const NO_GAME: &'static str = GameConsoleState::NO_GAME;

  /// The previews bus's volume, which the game never plays and so never lists.
  const PREVIEWS: &'static str = "audio.volumes.previews";

  pub(crate) fn get_view_mut(&mut self) -> &mut DevtoolsAudioPanel {
    &mut self.view
  }

  /// Shows what `heard` found in `audio`, or why nothing; settings and asks stay.
  fn show_heard(audio: &mut DevtoolsAudio, heard: &GameSoundHeard) {
    let report: Option<&WorldSoundReport> = heard.report.as_ref();

    let unlisted: usize = heard.count_unlisted(Self::VOICES);

    audio.absent = report.is_none().then(|| String::from(GameSoundHeard::NO_LEVEL));
    audio.unheard = heard.unheard.clone();
    audio.listener = report.map_or_else(Vec::new, Self::create_listener);
    audio.voices = report.map_or_else(DevtoolsTable::default, |_| {
      Self::create_voices(&heard.list_voices(Self::VOICES))
    });
    audio.unlisted = (unlisted > 0).then(|| format!("{unlisted} quieter voices not listed"));
    audio.music = report.map_or_else(Vec::new, |report| {
      Self::create_music(report.music.as_ref(), report.ambient.as_deref())
    });
    let music: Option<&WorldSoundMusicReport> = report.and_then(|report| report.music.as_ref());

    audio.tracks = music.map_or_else(Vec::new, |music| music.tracks.clone());
    audio.chosen = music.and_then(|music| music.chosen.clone());
    // The console's own reasons, as `music set` refuses then.
    audio.music_unavailable = match (report, music) {
      (None, _) => Some(String::from(GameConsoleMusic::NO_LEVEL)),
      (Some(_), None) => Some(String::from(GameConsoleMusic::NOT_READ)),
      (Some(_), Some(_)) => None,
    };
    audio.channels = report.map_or_else(DevtoolsTable::default, |report| Self::create_channels(&report.channels));
    audio.mixer = report.map_or_else(Vec::new, |report| Self::create_mixer(report, heard.gains));
    audio.findings = report.map_or_else(Vec::new, |report| {
      report.findings.iter().map(Self::describe_finding).collect()
    });
    audio.acoustics = report
      .and_then(|report| report.acoustics.as_ref())
      .map_or_else(Vec::new, Self::create_acoustics);
  }

  /// Lists `store`'s audio settings, the volumes and the background share, but the previews volume.
  fn list_settings(store: &GameSettingsStore) -> Vec<DevtoolsSetting> {
    GamePanelSettings::list(store, &[GameSettingsGroup::Audio], |_| Vec::new())
      .into_iter()
      .filter(|setting| setting.path != Self::PREVIEWS)
      .collect()
  }

  /// Describes whether and where the level is heard and the game time its schedules read.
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

  /// Creates one row per voice in list order (`GameSoundHeard::list_voices`).
  fn create_voices(voices: &[&WorldSoundVoiceReport]) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::text("sound"),
      DevtoolsTableColumn::text("kind"),
      DevtoolsTableColumn::text("category"),
      DevtoolsTableColumn::number("m"),
      DevtoolsTableColumn::number("gain"),
      DevtoolsTableColumn::number("occl"),
      DevtoolsTableColumn::text("through"),
      DevtoolsTableColumn::text("voice"),
      DevtoolsTableColumn::text("read"),
    ]);

    for voice in voices {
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

  /// Describes music state and the playing ambient.
  fn create_music(music: Option<&WorldSoundMusicReport>, ambient: Option<&str>) -> Vec<String> {
    let mut lines: Vec<String> = music.map_or_else(
      || vec![String::from(GameMusicReportText::NO_MUSIC)],
      GameMusicReportText::describe,
    );

    lines.push(ambient.map_or_else(
      || String::from("No ambient: the weather names none"),
      |ambient| format!("Ambient {ambient}"),
    ));

    lines
  }

  /// Creates one row per ambient channel in report order.
  fn create_channels(channels: &[WorldSoundChannelReport]) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::text("channel"),
      DevtoolsTableColumn::number("next s"),
    ]);

    for channel in channels {
      table.push(vec![
        channel.channel.clone(),
        format!("{:.1}", channel.wait.as_secs_f32()),
      ]);
    }

    table
  }

  /// Describes real voices against targets, mixer load and gains as last reported.
  fn create_mixer(report: &WorldSoundReport, gains: Option<AudioGains>) -> Vec<String> {
    let (Some(load), Some(gains)) = (report.mixer_load, gains) else {
      return Vec::new();
    };
    let buses: Vec<String> = AudioBus::ALL
      .into_iter()
      .map(|bus| format!("{} {:.2}", Self::name_bus(bus), gains.get_bus(bus)))
      .collect();

    vec![
      format!("Real voices {} of {} targets", report.real_voices, report.targets),
      format!("Mixer load {:.1}% of the device's period", load * 100.0),
      format!("Gains master {:.2}, {}", gains.master, buses.join(", ")),
    ]
  }

  /// Returns a mixer bus's settings volume name.
  fn name_bus(bus: AudioBus) -> &'static str {
    match bus {
      AudioBus::Music => "music",
      AudioBus::Ambience => "ambience",
      AudioBus::World => "world",
      AudioBus::Previews => "previews",
    }
  }

  /// Describes a refused sound, its source when known, and why.
  fn describe_finding(finding: &WorldSoundFinding) -> String {
    match finding.kind {
      Some(kind) => format!("{} ({}): {}", finding.sound, Self::name_kind(kind), finding.reason),
      None => format!("{}: {}", finding.sound, finding.reason),
    }
  }

  /// Describes whether acoustics run or why the scene is dry, traced walls, listener reverb and costs.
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

  /// Returns the table name of a sound's source.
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
      WorldSoundKind::Impact => "impact",
      WorldSoundKind::Weapon => "weapon",
      WorldSoundKind::Item => "item",
    }
  }

  /// Returns the table name of a sound category.
  fn name_category(category: WorldSoundCategory) -> &'static str {
    match category {
      WorldSoundCategory::Music => "music",
      WorldSoundCategory::Ambience => "ambience",
      WorldSoundCategory::World => "world",
    }
  }
}

impl GamePanelSource for GameAudioPanel {
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel {
    self.get_view_mut()
  }

  /// Fills the panel: settings relisted only when changed, then a level sound read when due and a game runs, with the
  /// data's age.
  fn fill(&mut self, context: &GamePanelContext<'_>) {
    let audio: &mut DevtoolsAudio = self.view.get_audio_mut();
    let settings: &GameAudioSettings = &context.settings.get().audio;

    if self.shown.as_ref() != Some(settings) {
      audio.settings = Self::list_settings(context.settings);
      self.shown = Some(settings.clone());
    }

    let Some(server) = context.audio else {
      Self::show_heard(audio, &GameSoundHeard::default());
      audio.absent = Some(String::from(Self::NO_GAME));
      audio.music_unavailable = Some(String::from(Self::NO_GAME));
      audio.answer = None;

      return;
    };

    if self.read.read_if_due(context.sound_view, server, context.now) {
      Self::show_heard(audio, self.read.get_heard());
    }

    audio.answer = self
      .read
      .get_age(context.now)
      .map(|age| DevtoolsAnswerAge::Answered { age });
  }

  /// Takes settings set and tracks picked as console lines, bounded as the console bounds them. A track no line takes
  /// is refused under the track list until one is taken.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    let audio: &mut DevtoolsAudio = self.view.get_audio_mut();
    let asked: Vec<DevtoolsAudioRequest> = audio.take_asked();

    asked
      .into_iter()
      .filter_map(|ask| match ask {
        DevtoolsAudioRequest::Setting { path, value } => GamePanelSettings::create_line(&path, value.as_ref()),
        DevtoolsAudioRequest::Track(track) => GamePanelAsk::take_line(
          GameMusicSetCommand::create_track_line(track.as_deref()),
          &mut audio.music_refusal,
        ),
      })
      .map(GamePanelAsk::Console)
      .collect()
  }
}
