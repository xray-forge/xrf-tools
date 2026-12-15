use std::time::Duration;

use serde_json::Value;
use xrf_world::{WorldSoundKind, WorldSoundReport, WorldSoundVoiceReport};

use crate::sound::game_sound_heard::GameSoundHeard;
use crate::sound::game_sound_reading::GameSoundReading;

/// Creates static voice `id` at `distance` metres, heard at `gain` when the audio took it.
fn voice(id: u64, distance: Option<f32>, gain: Option<f32>) -> WorldSoundVoiceReport {
  WorldSoundVoiceReport {
    id,
    sound: format!("sound_{id}"),
    kind: WorldSoundKind::Static,
    category: WorldSoundKind::Static.get_category(),
    object: None,
    position: [0.0; 3],
    is_2d: distance.is_none(),
    distance,
    gain,
    occlusion: None,
    transmission: None,
    reverb_send: None,
    is_binaural: false,
    is_real: false,
    is_loading: false,
    restarts: 0,
  }
}

#[test]
fn lists_the_voices_the_audio_panel_lists_in_its_order() {
  let heard: GameSoundHeard = GameSoundHeard {
    report: Some(WorldSoundReport {
      voices: vec![
        voice(1, Some(40.0), Some(0.2)),
        voice(2, None, Some(0.8)),
        voice(3, Some(5.0), None),
        voice(4, Some(3.0), Some(0.2)),
        voice(5, Some(1.0), None),
      ],
      ..WorldSoundReport::default()
    }),
    ..GameSoundHeard::default()
  };
  let listed: Vec<u64> = heard.list_voices(4).into_iter().map(|voice| voice.id).collect();
  let reading: Value = serde_json::to_value(GameSoundReading::of(&heard, Duration::from_millis(120), 4)).expect("JSON");
  let ids: Vec<u64> = reading["report"]["voices"]
    .as_array()
    .expect("the voices")
    .iter()
    .filter_map(|voice| voice["id"].as_u64())
    .collect();

  // The loudest first, equals the nearer first, those the audio has not heard after; the fifth left out.
  assert_eq!(listed, [2, 4, 1, 5]);
  assert_eq!(ids, listed, "the reading lists what the panel lists");
  assert_eq!(reading["unlistedVoices"], 1);
  assert_eq!(reading["ageMs"], 120);
  assert_eq!(
    reading["reportAbsent"],
    Value::Null,
    "present, null while a report is read"
  );
}

#[test]
fn says_nothing_is_heard_where_no_level_is_shown() {
  let reading: Value =
    serde_json::to_value(GameSoundReading::of(&GameSoundHeard::default(), Duration::ZERO, 50)).expect("JSON");

  assert_eq!(reading["reportAbsent"], "No level shown: nothing is heard");
  assert_eq!(reading["report"], Value::Null);
  assert_eq!(reading["unlistedVoices"], 0);
}
