use std::sync::Mutex;

use serde_json::{Value, json};
use xrf_collections::BTreeMap;
use xrf_game_command::{CommandArgument, CommandKind, CommandNoArguments, CommandSignature};
use xrf_game_presentation::GameFrameTimes;
use xrf_game_server::fixtures::fixture_server::read_back;
use xrf_game_server::{
  GameAlifeEventsReading, GameAlifeHistory, GameAlifeRead, GameCreatureFallsRead, GameCreaturePathsRead,
  GameDamageEventsReading, GameDamageHistory, GameDamageTableRead, GameEffectEventsReading, GameEffectHistory,
  GameFindRead, GameStateMachineListRead,
};
use xrf_game_settings::{GameLoadedSettings, GameSettingsStore};

use crate::control::read::declared::game_control_alife_read::{GameControlAlifeArguments, GameControlAlifeRead};
use crate::control::read::declared::game_control_effect_events_read::{
  GameControlEffectEventsArguments, GameControlEffectEventsRead,
};
use crate::control::read::declared::game_control_events_read::{GameControlEventsArguments, GameControlEventsRead};
use crate::control::read::declared::game_control_find_read::{GameControlFindArguments, GameControlFindRead};
use crate::control::read::declared::game_control_frame_read::{GameControlFrameArguments, GameControlFrameRead};
use crate::control::read::declared::game_control_object_read::{GameControlObjectArguments, GameControlObjectRead};
use crate::control::read::declared::game_control_sound_read::{GameControlSoundArguments, GameControlSoundRead};
use crate::control::read::declared::game_control_status_read::GameControlStatusRead;
use crate::control::read::declared::game_control_weather_read::GameControlWeatherRead;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;
use crate::devtools::game_audio_panel::GameAudioPanel;
use crate::game_tools::GameTools;
use crate::read::game_frame_section::GameFrameSection;
use crate::tests::fixtures::{ReadsFixture, create_lent};
use crate::timing::commands::game_timings_frame_command::GameTimingsFrameCommand;

fn read(name: &str, values: Value) -> Result<Value, String> {
  let store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  match ReadsFixture::default().read(name, values, &create_lent(&store, &frame_times), || {
    panic!("a read other than the status assembled its presentation")
  }) {
    GameReadReply::Now(answer) => answer,
    GameReadReply::Later(_) => panic!("with no game running, {name} answers at once"),
  }
}

fn find_read(name: &str) -> CommandSignature {
  GameTools::list_reads()
    .into_iter()
    .find(|signature| signature.name == name)
    .unwrap_or_else(|| panic!("{name} is a read"))
}

#[test]
fn reads_every_declared_reads_arguments_back_through_its_signature() {
  read_back::<GameControlStatusRead>(&CommandNoArguments {});
  read_back::<GameControlWeatherRead>(&CommandNoArguments {});

  for rows in [None, Some(0), Some(200)] {
    read_back::<GameControlAlifeRead>(&GameControlAlifeArguments { rows });
  }

  for (after_tick, rows) in [(None, None), (Some(0), None), (Some(12), Some(200))] {
    read_back::<GameControlEventsRead>(&GameControlEventsArguments { after_tick, rows });
    read_back::<GameControlEffectEventsRead>(&GameControlEffectEventsArguments {
      creature: after_tick,
      after_tick,
      rows,
    });
  }

  for (rows, text) in [(None, "bar_stalker"), (Some(3), "a name of words")] {
    read_back::<GameControlFindRead>(&GameControlFindArguments {
      rows,
      text: String::from(text),
    });
  }

  for object in ["57", "zaton.zat_b7_door"] {
    read_back::<GameControlObjectRead>(&GameControlObjectArguments {
      object: String::from(object),
    });
  }

  for voices in [None, Some(0), Some(200)] {
    read_back::<GameControlSoundRead>(&GameControlSoundArguments { voices });
  }

  read_back::<GameControlFrameRead>(&GameControlFrameArguments::default());
  read_back::<GameControlFrameRead>(&GameControlFrameArguments {
    sections: vec![GameFrameSection::Intervals, GameFrameSection::Times],
    seconds: None,
  });
}

#[test]
fn lists_each_read_once_and_runs_every_one_it_lists() {
  let names: Vec<&str> = GameTools::list_reads().iter().map(|signature| signature.name).collect();

  assert_eq!(
    names,
    [
      "status",
      "alife",
      "events",
      "find",
      "object",
      "relation",
      "paths",
      "falls",
      "effects",
      "effect_events",
      "damage_events",
      "damage_table",
      "navigation",
      "quests",
      "state_machines",
      "state_machine",
      "frame",
      "weather",
      "sound"
    ]
  );

  for name in names.into_iter().filter(|name| *name != "status") {
    let answer: Result<Value, String> = read(name, json!({}));

    assert!(
      !answer.is_err_and(|reason| reason.contains("is no read")),
      "{name} is dispatched"
    );
  }
}

#[test]
fn refuses_an_unknown_read_and_another_reads_argument_naming_what_there_is() {
  for (name, values, refusal) in [
    (
      "dreams",
      json!({}),
      "'dreams' is no read: one of status, alife, events, find, object, relation, paths, falls, effects, effect_events, damage_events, damage_table, navigation, quests, state_machines, state_machine, frame, weather, sound",
    ),
    (
      "alife",
      json!({ "voices": 3 }),
      "alife takes no argument voices; it takes rows",
    ),
    (
      "weather",
      json!({ "rows": 3 }),
      "weather takes no argument rows; it takes none",
    ),
  ] {
    assert_eq!(read(name, values), Err(String::from(refusal)));
  }
}

#[test]
fn refuses_a_value_past_its_bound_and_takes_one_at_it() {
  for (name, values, refusal) in [
    ("alife", json!({ "rows": 201 }), "rows is 201, past its bounds 0 to 200"),
    (
      "events",
      json!({ "rows": 201 }),
      "rows is 201, past its bounds 0 to 200",
    ),
    (
      "find",
      json!({ "text": "a", "rows": 201 }),
      "rows is 201, past its bounds 0 to 200",
    ),
    (
      "sound",
      json!({ "voices": 201 }),
      "voices is 201, past its bounds 0 to 200",
    ),
    (
      "frame",
      json!({ "seconds": 0 }),
      "seconds is 0, past its bounds above 0 to 10",
    ),
    (
      "frame",
      json!({ "seconds": 10.5 }),
      "seconds is 10.5, past its bounds above 0 to 10",
    ),
    (
      "find",
      json!({ "text": "x".repeat(201) }),
      "text is 201 characters, past the 200 it takes",
    ),
    ("find", json!({}), "find needs its text: find [rows] <text>"),
    (
      "frame",
      json!({ "sections": ["shadows"] }),
      "'shadows' is no sections: one of times, phases, groups, passes, sizes, counts, memory, graph, intervals",
    ),
    ("find", json!({ "text": "" }), GameControlFindRead::BLANK),
    ("find", json!({ "text": " \t" }), GameControlFindRead::BLANK),
    (
      "events",
      json!({ "after_tick": 9_007_199_254_740_992_u64 }),
      "after_tick is 9007199254740992, past its bounds 0 to 9007199254740991",
    ),
    (
      "object",
      json!({ "object": "x".repeat(129) }),
      "object is 129 characters, past the 128 it takes",
    ),
  ] {
    assert_eq!(
      read(name, values.clone()),
      Err(String::from(refusal)),
      "{name} {values}"
    );
  }

  for (name, values) in [
    ("alife", json!({ "rows": 200 })),
    ("paths", json!({ "rows": 200 })),
    ("falls", json!({ "rows": 200 })),
    ("navigation", json!({ "point": [1.0, 2.0, -3.5] })),
    ("quests", json!({ "text": "jup", "rows": 200 })),
    ("state_machines", json!({ "text": "jup", "rows": 200 })),
    ("state_machine", json!({ "name": "jup.door" })),
    ("find", json!({ "text": "ы".repeat(200), "rows": 200 })),
    ("find", json!({ "text": "a name of words" })),
  ] {
    assert_eq!(
      read(name, values.clone()),
      Err(String::from(GameReadLine::NO_LOOP)),
      "taken, with no game to read: {name} {values}"
    );
  }

  assert!(read("frame", json!({ "seconds": 10 })).is_ok());
}

#[test]
fn answers_the_default_sections_where_a_frame_read_names_none() {
  let named: Value = read("frame", json!({ "sections": GameFrameSection::DEFAULT })).expect("a frame");

  assert_eq!(read("frame", json!({})).as_ref(), Ok(&named));
  assert_eq!(read("frame", json!({ "sections": [] })).as_ref(), Ok(&named));
  assert_ne!(
    read("frame", json!({ "sections": ["intervals"] })).as_ref(),
    Ok(&named),
    "the sections named are those answered"
  );
}

/// The bridge merges arguments that share a name, so they must share kind and bounds.
#[test]
fn gives_an_argument_reads_share_by_name_one_kind_and_bounds() {
  let mut shared: BTreeMap<&str, CommandKind> = BTreeMap::new();

  for signature in GameTools::list_reads() {
    for CommandArgument { name, kind, .. } in signature.arguments {
      assert_ne!(name, "what", "the bridge names the read by it");
      assert_eq!(
        shared.entry(name).or_insert_with(|| kind.clone()),
        &kind,
        "{name} of {}",
        signature.name
      );
    }
  }
}

/// A doc comment cannot hold a constant, so the numbers the help states are checked here.
#[test]
fn states_the_kept_history_and_each_default_as_they_are() {
  let help = |read: &str, argument: &str| -> &'static str {
    find_read(read)
      .arguments
      .iter()
      .find(|taken| taken.name == argument)
      .unwrap_or_else(|| panic!("{read} takes {argument}"))
      .help
  };

  assert!(
    find_read("events")
      .about
      .contains(&format!("the last {} kept", GameAlifeHistory::CAPACITY))
  );
  assert!(
    find_read("effect_events")
      .about
      .contains(&format!("the last {} kept", GameEffectHistory::CAPACITY))
  );

  assert!(
    find_read("damage_events")
      .about
      .contains(&format!("the last {} kept", GameDamageHistory::CAPACITY))
  );
  assert!(help("damage_table", "power").contains(&format!("{} by default", GameDamageTableRead::POWER)));

  for (read, argument, default) in [
    ("alife", "rows", GameAlifeRead::PANEL.rows),
    ("events", "rows", GameAlifeEventsReading::ROWS),
    ("effect_events", "rows", GameEffectEventsReading::ROWS),
    ("damage_events", "rows", GameDamageEventsReading::ROWS),
    ("paths", "rows", GameCreaturePathsRead::PANEL.rows),
    ("falls", "rows", GameCreatureFallsRead::PANEL.rows),
    ("quests", "rows", GameStateMachineListRead::ROWS),
    ("state_machines", "rows", GameStateMachineListRead::ROWS),
    ("find", "rows", GameFindRead::ROWS),
    ("sound", "voices", GameAudioPanel::VOICES),
  ] {
    assert!(
      help(read, argument).contains(&format!("{default} by default")),
      "{read} {argument}"
    );
  }

  assert!(help("frame", "seconds").contains(&format!("{} by default", GameTimingsFrameCommand::SPAN.as_secs())));
}
