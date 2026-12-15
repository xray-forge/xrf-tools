use std::sync::Mutex;
use std::time::{Duration, Instant};

use xrf_audio::{AudioAcousticsReport, AudioEmitterReport, AudioSceneReport, AudioServer};
use xrf_audio_scene::AudioVolumes;
use xrf_error::XrfResult;
use xrf_game_console::ConsoleReply;
use xrf_game_devtools::{DevtoolsAnswerAge, DevtoolsAudio, DevtoolsAudioRequest};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_renderer_contract::RenderSceneId;
use xrf_setting_schema::{SettingKind, SettingValue};
use xrf_world::{
  WorldMusicCommand, WorldSceneSound, WorldSoundAcousticsReport, WorldSoundChannelReport, WorldSoundFinding,
  WorldSoundKind, WorldSoundMusicReport, WorldSoundReport, WorldSoundVoiceReport,
};

use crate::console::game_console::GameConsole;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::render::game_frame_times::GameFrameTimes;
use crate::sound::game_sound_server::GameSoundServer;
use crate::sound::game_sound_view::GameSoundView;
use crate::tests::fixtures::{StubView, console, create_lent, extensions, lend_play, silent_audio};
use crate::tools::devtools::game_audio_panel::GameAudioPanel;
use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::devtools::game_panel_source::GamePanelSource;

/// View double showing scene 1 playing `voices` at 09:30 game time, with a track, a channel, a refusal and the last
/// joined audio side.
struct PlayingView {
  voices: Vec<WorldSoundVoiceReport>,
}

impl GameSoundView for PlayingView {
  fn report_sound(&self) -> Option<WorldSceneSound> {
    Some(WorldSceneSound {
      scene: RenderSceneId(1),
      report: WorldSoundReport {
        is_audible: true,
        listener: [1.0, 2.0, 3.0],
        game_time: 9 * 3_600_000 + 30 * 60_000,
        voices: self.voices.clone(),
        music: Some(WorldSoundMusicReport {
          track: Some(String::from("zaton_1")),
          position: Duration::from_secs(72),
          length: Duration::from_secs(180),
          wait: Duration::ZERO,
          chosen: None,
          tracks: vec![String::from("zaton_1"), String::from("zaton_2")],
        }),
        ambient: Some(String::from("zat_day")),
        channels: vec![WorldSoundChannelReport {
          channel: String::from("zat_birds"),
          wait: Duration::from_millis(2500),
        }],
        findings: vec![WorldSoundFinding {
          sound: String::from("ambient\\gone"),
          kind: Some(WorldSoundKind::Static),
          reason: String::from("the file is missing"),
        }],
        real_voices: 2,
        targets: 1024,
        mixer_load: Some(0.034),
        acoustics: Some(WorldSoundAcousticsReport {
          failure: None,
          triangles: Some(120_000),
          geometry_failure: None,
          reverb_times: [1.2, 0.9, 0.5],
          build_ms: 812.5,
          direct_ms: 0.25,
          reflections_ms: 1.5,
        }),
      },
    })
  }

  fn play_music(&self, _: &WorldMusicCommand) -> bool {
    true
  }
}

/// Creates a `kind` voice playing `sound` `distance` metres away, heard at `gain` when the audio took it.
fn voice(
  id: u64,
  sound: &str,
  kind: WorldSoundKind,
  distance: Option<f32>,
  gain: Option<f32>,
) -> WorldSoundVoiceReport {
  WorldSoundVoiceReport {
    id,
    sound: String::from(sound),
    kind,
    category: kind.get_category(),
    object: None,
    position: [0.0; 3],
    is_2d: distance.is_none(),
    distance,
    gain,
    occlusion: gain.map(|_| 0.75),
    transmission: gain.map(|_| [0.5, 0.25, 0.125]),
    reverb_send: None,
    is_binaural: false,
    is_real: gain.is_some_and(|gain| gain > 0.1),
    is_loading: id == 4,
    restarts: 0,
  }
}

/// Audio double hearing scene 1 with music at a quarter and reporting its mixer; it hears voice 1 at 0.9 unoccluded.
struct HearingServer;

impl GameSoundServer for HearingServer {
  fn describe_scene(&self, scene: u32) -> XrfResult<Option<AudioSceneReport>> {
    Ok((scene == 1).then(|| {
      AudioSceneReport {
        emitters: vec![AudioEmitterReport {
          id: 1,
          gain: 0.9,
          occlusion: 1.0,
          transmission: [1.0; 3],
          reverb_send: 0.0,
          is_binaural: false,
          is_real: true,
          is_loading: false,
          restarts: 0,
        }],
        real_voices: 2,
        targets: 1024,
        mixer_load: 0.034,
        acoustics: AudioAcousticsReport {
          failure: None,
          triangles: Some(120_000),
          geometry_failure: None,
          reverb_times: [1.2, 0.9, 0.5],
          build_ms: 812.5,
          direct_ms: 0.25,
          reflections_ms: 1.5,
        },
        gains: AudioVolumes {
          music: 0.25,
          ..AudioVolumes::default()
        }
        .get_gains(),
        ..AudioSceneReport::default()
      }
    }))
  }
}

/// Fills the panel at `now` from `view`, with the running game `audio` or none, at default settings.
fn fill(
  panel: &mut GameAudioPanel,
  view: &dyn GameSoundView,
  audio: Option<&dyn GameSoundServer>,
  now: Instant,
) -> DevtoolsAudio {
  fill_with(panel, view, audio, now, GameSettings::default())
}

/// Fills the panel as `fill` does, with `settings`.
fn fill_with(
  panel: &mut GameAudioPanel,
  view: &dyn GameSoundView,
  audio: Option<&dyn GameSoundServer>,
  now: Instant,
  settings: GameSettings,
) -> DevtoolsAudio {
  let store: GameSettingsStore = GameSettingsStore::new(settings, Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  panel.fill(&GamePanelContext {
    sound_view: view,
    audio,
    now,
    ..create_lent(&store, &frame_times)
  });

  panel.get_view_mut().get_audio_mut().clone()
}

#[test]
fn says_no_game_runs_and_reads_nothing_but_shows_the_settings_to_set() {
  let mut settings: GameSettings = GameSettings::default();

  settings.set_entry("audio.volumes.music", "0.5").expect("a volume");
  let shown: DevtoolsAudio = fill_with(
    &mut GameAudioPanel::default(),
    &StubView,
    None,
    Instant::now(),
    settings,
  );
  let listed: Vec<(&str, &SettingValue)> = shown
    .settings
    .iter()
    .map(|setting| {
      (
        setting.path.as_str(),
        setting.value.as_ref().expect("every audio setting is set"),
      )
    })
    .collect();

  assert_eq!(
    shown.absent.as_deref(),
    Some("No game runs: wait for the one opening, or start one with 'start <spawn>'")
  );
  assert_eq!(shown.answer, None, "no read to age");
  assert!(shown.listener.is_empty() && shown.voices.is_empty());
  assert_eq!(
    listed,
    [
      ("audio.volumes.master", &SettingValue::Fraction(1.0)),
      ("audio.volumes.music", &SettingValue::Fraction(0.5)),
      ("audio.volumes.ambience", &SettingValue::Fraction(1.0)),
      ("audio.volumes.world", &SettingValue::Fraction(1.0)),
      ("audio.background", &SettingValue::Fraction(0.0)),
    ],
    "as the settings hold them, in declared order, the previews bus left out"
  );
  assert!(
    shown
      .settings
      .iter()
      .all(|setting| matches!(&setting.field.kind, SettingKind::Number(number) if number.max == 1.0)),
    "each a share its schema bounds from 0 to 1, drawn as a slider: {:?}",
    shown.settings
  );
  assert!(shown.tracks.is_empty());
  assert_eq!(
    shown.music_unavailable.as_deref(),
    Some("No game runs: wait for the one opening, or start one with 'start <spawn>'"),
    "the track list drawn disabled under the console's own reason"
  );
}

#[test]
fn offers_the_levels_tracks_from_the_report_and_says_why_none_can_be_picked_without_a_level() {
  let view: PlayingView = PlayingView { voices: Vec::new() };
  let shown: DevtoolsAudio = fill(
    &mut GameAudioPanel::default(),
    &view,
    Some(&HearingServer),
    Instant::now(),
  );

  assert_eq!(shown.tracks, ["zaton_1", "zaton_2"]);
  assert_eq!(shown.chosen, None, "the schedule picks");
  assert_eq!(shown.music_unavailable, None);

  let level: DevtoolsAudio = fill(
    &mut GameAudioPanel::default(),
    &StubView,
    Some(&HearingServer),
    Instant::now(),
  );

  assert_eq!(
    level.music_unavailable.as_deref(),
    Some("No level shown: no music plays")
  );
}

#[test]
fn makes_a_track_picked_and_auto_the_console_lines_that_set_them() {
  let mut panel: GameAudioPanel = GameAudioPanel::default();
  let audio = panel.get_view_mut().get_audio_mut();

  audio.ask(DevtoolsAudioRequest::Track(Some(String::from("zaton_2"))));
  audio.ask(DevtoolsAudioRequest::Track(None));

  let lines: Vec<String> = panel
    .take_asks()
    .into_iter()
    .map(|GamePanelAsk::Console(line)| line)
    .collect();

  assert_eq!(lines, ["music set zaton_2", "music set auto"]);
}

#[test]
fn refuses_a_track_no_line_takes_under_the_list_until_one_is_taken() {
  let mut panel: GameAudioPanel = GameAudioPanel::default();

  panel
    .get_view_mut()
    .get_audio_mut()
    .ask(DevtoolsAudioRequest::Track(Some(String::from("zaton 3"))));

  assert!(panel.take_asks().is_empty(), "no line holds a track of two words");
  assert_eq!(
    panel.get_view_mut().get_audio_mut().music_refusal.as_deref(),
    Some("track is one word, not 'zaton 3'")
  );

  panel
    .get_view_mut()
    .get_audio_mut()
    .ask(DevtoolsAudioRequest::Track(None));

  assert_eq!(panel.take_asks().len(), 1);
  assert_eq!(panel.get_view_mut().get_audio_mut().music_refusal, None);
}

#[test]
fn makes_each_setting_let_go_the_console_line_that_sets_it_and_the_console_takes_it_without_a_game() {
  let mut panel: GameAudioPanel = GameAudioPanel::default();
  let mut store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut extensions: GameExtensions = extensions();
  let mut console: GameConsole = console();

  for (path, value) in [("audio.volumes.music", 0.25), ("audio.background", 0.33)] {
    panel.get_view_mut().get_audio_mut().ask(DevtoolsAudioRequest::Setting {
      path: String::from(path),
      value: Some(SettingValue::Fraction(value)),
    });
  }

  let lines: Vec<String> = panel
    .take_asks()
    .into_iter()
    .map(|GamePanelAsk::Console(line)| line)
    .collect();

  assert_eq!(lines, ["audio.volumes.music 0.25", "audio.background 0.33"]);
  assert!(panel.take_asks().is_empty(), "taken once");

  for line in &lines {
    let ConsoleReply::Now(answer) = console.execute(
      lend_play(&mut store, &mut extensions, &mut GameWindowInput::default()),
      None,
      line,
    ) else {
      panic!("'{line}' answered later");
    };

    assert!(!answer.is_failed, "{answer:?}");
  }

  assert!((store.get().audio.volumes.music - 0.25).abs() < 1e-6);
  assert!((store.get().audio.background - 0.33).abs() < 1e-6);
}

#[test]
fn says_no_level_is_shown_with_the_reads_age() {
  let audio: AudioServer = silent_audio();
  let mut panel: GameAudioPanel = GameAudioPanel::default();
  let start: Instant = Instant::now();

  fill(&mut panel, &StubView, Some(&audio), start);

  let shown: DevtoolsAudio = fill(&mut panel, &StubView, Some(&audio), start + Duration::from_millis(100));

  assert_eq!(shown.absent.as_deref(), Some("No level shown: nothing is heard"));
  assert_eq!(
    shown.answer,
    Some(DevtoolsAnswerAge::Answered {
      age: Duration::from_millis(100)
    })
  );
  assert!(shown.listener.is_empty());
}

#[test]
fn lists_the_voices_loudest_first_those_not_heard_after_with_every_section_made() {
  let view: PlayingView = PlayingView {
    voices: vec![
      voice(1, "ambient\\wind", WorldSoundKind::Channel, None, Some(0.2)),
      voice(
        2,
        "material\\dirt\\step1",
        WorldSoundKind::Footstep,
        Some(1.5),
        Some(0.8),
      ),
      voice(3, "anomaly\\buzz", WorldSoundKind::Anomaly, Some(40.0), Some(0.05)),
      voice(4, "ambient\\new", WorldSoundKind::Static, Some(10.0), None),
    ],
  };
  let shown: DevtoolsAudio = fill(
    &mut GameAudioPanel::default(),
    &view,
    Some(&HearingServer),
    Instant::now(),
  );
  let rows: Vec<Vec<&str>> = shown
    .voices
    .get_rows()
    .iter()
    .map(|row| row.iter().map(String::as_str).collect())
    .collect();

  assert_eq!(shown.unheard, None, "the audio heard the scene");
  assert_eq!(
    shown.listener,
    [
      "Heard from this view",
      "Listener at x 1.0 y 2.0 z 3.0",
      "Game time 09:30 the schedules read"
    ]
  );
  assert!(shown.voices.format_lines()[0].starts_with("sound "));
  assert_eq!(
    rows,
    [
      // Joined: the audio hears it at 0.9, louder than the world's own report said, with no wall in its way.
      vec![
        "ambient\\wind",
        "channel",
        "ambience",
        "2d",
        "0.90",
        "1.00",
        "1.00 1.00 1.00",
        "real",
        ""
      ],
      vec![
        "material\\dirt\\step1",
        "footstep",
        "world",
        "1.5",
        "0.80",
        "0.75",
        "0.50 0.25 0.12",
        "real",
        ""
      ],
      vec![
        "anomaly\\buzz",
        "anomaly",
        "world",
        "40.0",
        "0.05",
        "0.75",
        "0.50 0.25 0.12",
        "virtual",
        ""
      ],
      vec![
        "ambient\\new",
        "static",
        "ambience",
        "10.0",
        "-",
        "-",
        "-",
        "-",
        "loading"
      ],
    ]
  );
  assert_eq!(shown.unlisted, None);
  assert_eq!(
    shown.music,
    [
      "Track zaton_1 at 1:12 of 3:00",
      "Picked by the schedule from 2 tracks",
      "Ambient zat_day"
    ]
  );
  assert_eq!(
    shown.channels.format_lines(),
    ["channel    next s", "zat_birds     2.5"]
  );
  assert_eq!(
    shown.mixer,
    [
      "Real voices 2 of 1024 targets",
      "Mixer load 3.4% of the device's period",
      "Gains master 1.00, music 0.25, ambience 1.00, world 1.00, previews 1.00"
    ]
  );
  assert_eq!(shown.findings, ["ambient\\gone (static): the file is missing"]);
  assert_eq!(
    shown.acoustics,
    [
      "The acoustics run",
      "Walls: 120000 triangles",
      "Reverb 1.20 0.90 0.50 s below 800 Hz, to 8 kHz and above",
      "Walls built in 812.5 ms; last direct 0.25 ms, reflections 1.50 ms"
    ]
  );
}

#[test]
fn lists_the_fifty_loudest_and_counts_the_rest() {
  let view: PlayingView = PlayingView {
    voices: (0..60)
      .map(|id| {
        voice(
          id,
          &format!("sound_{id}"),
          WorldSoundKind::Static,
          Some(1.0),
          Some(id as f32 / 100.0),
        )
      })
      .collect(),
  };
  let shown: DevtoolsAudio = fill(
    &mut GameAudioPanel::default(),
    &view,
    Some(&silent_audio()),
    Instant::now(),
  );

  assert_eq!(shown.voices.get_rows().len(), 50);
  assert_eq!(shown.voices.get_rows()[0][0], "sound_59", "the loudest first");
  assert_eq!(shown.unlisted.as_deref(), Some("10 quieter voices not listed"));
}
