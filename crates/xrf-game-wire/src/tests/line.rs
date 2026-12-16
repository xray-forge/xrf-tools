use std::time::Duration;

use serde_json::{Value, json};

use crate::description::game_console_description::GameConsoleDescription;
use crate::description::game_description::GameDescription;
use crate::description::game_description_digest::GameDescriptionDigest;
use crate::description::game_launch_description::GameLaunchDescription;
use crate::game_attach::GameAttach;
use crate::line::arguments::game_capture_mode::GameCaptureMode;
use crate::line::arguments::game_input::GameInput;
use crate::line::arguments::read::game_frame_section::GameFrameSection;
use crate::line::arguments::read::game_read_subject::GameReadSubject;
use crate::line::arguments::wait::game_wait_flow::GameWaitFlow;
use crate::line::arguments::wait::game_wait_request::GameWaitRequest;
use crate::line::arguments::wait::game_wait_until::GameWaitUntil;
use crate::line::game_describe_result::GameDescribeResult;
use crate::line::game_error_code::GameErrorCode;
use crate::line::game_event::GameEvent;
use crate::line::game_line::GameLine;
use crate::line::game_request::GameRequest;
use crate::line::game_request_kind::GameRequestKind;
use crate::line::game_response::GameResponse;

#[test]
fn reads_a_request_line_with_its_kinds_arguments_beside_its_id() {
  assert_eq!(
    GameRequest::parse(r#" {"id":"3","kind":"command","name":"camera pose","values":{"position":[1,2,3]}} "#),
    Some(GameRequest {
      id: String::from("3"),
      kind: GameRequestKind::Command {
        name: String::from("camera pose"),
        values: json!({ "position": [1, 2, 3] }),
      },
    })
  );
  assert_eq!(
    GameRequest::parse(r#"{"id":"6","kind":"command","values":{"position":[1,2,3]}}"#),
    None,
    "a command is named"
  );
  assert_eq!(
    GameRequest::parse(r#"{"id":"8","kind":"console","line":"settings list shadows"}"#).map(|request| request.kind),
    Some(GameRequestKind::Console {
      line: String::from("settings list shadows"),
    })
  );
  assert_eq!(GameRequest::parse(r#"{"id":"5","kind":"dance"}"#), None);
  assert_eq!(GameRequest::parse("not json"), None);
}

#[test]
fn refuses_a_line_with_an_id_but_no_request_it_reads_by_its_kind_and_skips_one_without() {
  let refuse = |line: &str| {
    GameRequest::read(line)
      .expect_err("no request")
      .expect("an id to answer")
  };
  let unknown: GameResponse = refuse(r#"{"id":"7d6818fc-1","kind":"pose","position":[1,2,3]}"#);

  assert_eq!(unknown.id, "7d6818fc-1");
  assert!(!unknown.ok);
  assert_eq!(unknown.code, Some(GameErrorCode::UnreadableRequest));
  assert_eq!(
    unknown.error.as_deref(),
    Some(
      "a 'pose' request is not one this game takes: unknown variant `pose`, expected one of `read`, `command`, \
          `describe`, `input`, `console`, `wait`, `capture`, `quit`"
    )
  );
  assert_eq!(
    refuse(r#"{"id":"6","kind":"command","values":{}}"#).error.as_deref(),
    Some("a 'command' request is not one this game takes: missing field `name`"),
    "a known kind with fields it cannot read"
  );
  assert_eq!(
    refuse(r#"{"id":"8"}"#).error.as_deref(),
    Some("the request is not one this game takes: missing field `kind`")
  );
  assert_eq!(
    serde_json::to_value(&unknown).expect("written")["code"],
    json!("unreadable_request")
  );

  for line in [r#"{"kind":"pose"}"#, r#"{"id":5,"kind":"pose"}"#, "not json", "[1]"] {
    assert_eq!(GameRequest::read(line), Err(None), "{line} carries no id to answer");
  }

  assert_eq!(
    GameLine::parse(r#"{"id":"2","ok":false,"error":"no frame"}"#),
    Some(GameLine::Response(GameResponse::fail("2", "no frame"))),
    "a game older than the code answers without one"
  );
}

/// Parses the subject of a read line; `None` for other lines.
fn parse_subject(line: &str) -> Option<GameReadSubject> {
  match GameRequest::parse(line)?.kind {
    GameRequestKind::Read { subject } => Some(subject),
    _ => None,
  }
}

#[test]
fn parses_each_read_subject_with_its_arguments() {
  assert_eq!(
    parse_subject(r#"{"id":"1","kind":"read","what":"status"}"#),
    Some(GameReadSubject::Status {})
  );
  assert_eq!(
    parse_subject(r#"{"id":"2","kind":"read","what":"alife"}"#),
    Some(GameReadSubject::Alife { rows: None })
  );
  assert_eq!(
    parse_subject(r#"{"id":"3","kind":"read","what":"alife","rows":120}"#),
    Some(GameReadSubject::Alife { rows: Some(120) })
  );
  assert_eq!(
    parse_subject(r#"{"id":"4","kind":"read","what":"object","object_id":13321}"#),
    Some(GameReadSubject::Object { object_id: 13_321 })
  );
  assert_eq!(
    parse_subject(r#"{"id":"5","kind":"read","what":"frame","sections":["graph","times"],"seconds":2.5}"#),
    Some(GameReadSubject::Frame {
      sections: Some(vec![GameFrameSection::Graph, GameFrameSection::Times]),
      seconds: Some(2.5),
    })
  );
  assert_eq!(
    parse_subject(r#"{"id":"6","kind":"read","what":"weather"}"#),
    Some(GameReadSubject::Weather {})
  );
  assert_eq!(
    parse_subject(r#"{"id":"7","kind":"read","what":"sound","voices":18446744073709551615}"#)
      .and_then(|subject| subject.check()),
    Some(format!("'voices' {} is past the 200 a read lists", u64::MAX)),
    "a count past the bound reads, and its check refuses it on either side"
  );
  assert_eq!(
    parse_subject(r#"{"id":"8","kind":"read","what":"object"}"#),
    None,
    "an object read needs its id"
  );
  assert_eq!(
    parse_subject(r#"{"id":"9","kind":"read","what":"find","text":"stalker","rows":20}"#),
    Some(GameReadSubject::Find {
      text: String::from("stalker"),
      rows: Some(20),
    })
  );
  assert_eq!(
    parse_subject(r#"{"id":"10","kind":"read","what":"find"}"#),
    None,
    "a find needs its text"
  );
  assert_eq!(
    parse_subject(r#"{"id":"11","kind":"read","what":"events"}"#),
    Some(GameReadSubject::Events {
      after_tick: None,
      rows: None,
    })
  );
  assert_eq!(
    parse_subject(r#"{"id":"12","kind":"read","what":"events","after_tick":4210,"rows":20}"#),
    Some(GameReadSubject::Events {
      after_tick: Some(4210),
      rows: Some(20),
    })
  );
}

#[test]
fn refuses_an_events_read_past_its_tick_or_rows_on_either_side() {
  let events = |after_tick: Option<u64>, rows: Option<u64>| GameReadSubject::Events { after_tick, rows }.check();

  assert_eq!(events(None, None), None);
  assert_eq!(events(Some(GameReadSubject::MOST_TICK), Some(200)), None);
  assert_eq!(
    events(Some(GameReadSubject::MOST_TICK + 1), None),
    Some(String::from(
      "9007199254740992 is no tick: a tick is a number of at most 53 bits, as an events read gives it"
    ))
  );
  assert_eq!(
    events(Some(0), Some(201)),
    Some(String::from("'rows' 201 is past the 200 a read lists"))
  );
}

#[test]
fn refuses_a_find_of_a_blank_or_overlong_text_or_past_its_rows_on_either_side() {
  let find = |text: &str, rows: Option<u64>| {
    GameReadSubject::Find {
      text: String::from(text),
      rows,
    }
    .check()
  };
  let blank: Option<String> = Some(String::from(
    "a find needs a text to look for: part of a name, section, class or story id, or an id",
  ));

  assert_eq!(find("", None), blank);
  assert_eq!(find(" \t ", None), blank);
  assert_eq!(
    find(&"a".repeat(201), None),
    Some(String::from(
      "a find's text of 201 characters is past the 200 it looks for"
    ))
  );
  assert_eq!(
    find("stalker", Some(201)),
    Some(String::from("'rows' 201 is past the 200 a read lists"))
  );
  assert_eq!(find("stalker", Some(200)), None);
  assert_eq!(find(&"ы".repeat(200), None), None, "counted in characters, not bytes");
}

#[test]
fn refuses_a_read_of_an_unknown_subject() {
  assert_eq!(GameRequest::parse(r#"{"id":"1","kind":"read","what":"dreams"}"#), None);
  assert_eq!(GameRequest::parse(r#"{"id":"2","kind":"read"}"#), None);
  assert_eq!(
    GameRequest::parse(r#"{"id":"3","kind":"status"}"#),
    None,
    "the read took its place"
  );
  assert_eq!(
    GameRequest::parse(r#"{"id":"4","kind":"read","what":"frame","sections":["shadows"]}"#),
    None
  );
}

/// Returns why the game cannot read `line`, which carries an id, so it is answered.
fn refuse_line(line: &str) -> String {
  GameRequest::read(line)
    .expect_err("no request")
    .and_then(|refused| refused.error)
    .expect("a refusal in words")
}

#[test]
fn refuses_an_argument_another_read_subject_takes_naming_it_and_those_this_one_does() {
  for (arguments, refusal) in [
    (
      r#""what":"status","rows":5"#,
      "unknown field `rows`, there are no fields",
    ),
    (
      r#""what":"weather","seconds":1"#,
      "unknown field `seconds`, there are no fields",
    ),
    (
      r#""what":"alife","voices":5"#,
      "unknown field `voices`, expected `rows`",
    ),
    (
      r#""what":"events","text":"a""#,
      "unknown field `text`, expected `after_tick` or `rows`",
    ),
    (
      r#""what":"object","object_id":1,"rows":5"#,
      "unknown field `rows`, expected `object_id`",
    ),
    (
      r#""what":"find","text":"a","after_tick":1"#,
      "unknown field `after_tick`, expected `text` or `rows`",
    ),
    (
      r#""what":"frame","rows":5"#,
      "unknown field `rows`, expected `sections` or `seconds`",
    ),
    (r#""what":"sound","rows":5"#, "unknown field `rows`, expected `voices`"),
  ] {
    // The request's own id and kind stand on the same line, and neither is ever the unknown one.
    for line in [
      format!(r#"{{"id":"1","kind":"read",{arguments}}}"#),
      format!(r#"{{{arguments},"kind":"read","id":"1"}}"#),
    ] {
      assert_eq!(
        refuse_line(&line),
        format!("a 'read' request is not one this game takes: {refusal}"),
        "{line}"
      );
    }
  }
}

#[test]
fn writes_a_read_with_its_subject_beside_its_kind() {
  let line: String = serde_json::to_string(&GameRequest {
    id: String::from("9"),
    kind: GameRequestKind::Read {
      subject: GameReadSubject::Alife { rows: Some(10) },
    },
  })
  .expect("it serializes");

  assert_eq!(line, r#"{"id":"9","kind":"read","what":"alife","rows":10}"#);

  for (subject, name) in [
    (GameReadSubject::Status {}, "status"),
    (GameReadSubject::Weather {}, "weather"),
  ] {
    let request: GameRequest = GameRequest {
      id: String::from("9"),
      kind: GameRequestKind::Read { subject },
    };
    let line: String = serde_json::to_string(&request).expect("it serializes");

    assert_eq!(line, format!(r#"{{"id":"9","kind":"read","what":"{name}"}}"#));
    assert_eq!(GameRequest::parse(&line), Some(request));
  }
}

#[test]
fn reads_a_wait_of_each_goal() {
  let wait = |line: &str| GameRequest::parse(line).map(|request| request.kind);

  let request = |until: GameWaitUntil| GameWaitRequest {
    until,
    timeout_ms: None,
    console: None,
  };

  assert_eq!(
    wait(r#"{"id":"1","kind":"wait","goal":"tick","tick":4210}"#),
    Some(GameRequestKind::Wait(request(GameWaitUntil::Tick { tick: 4210 })))
  );
  assert_eq!(
    wait(r#"{"id":"2","kind":"wait","goal":"ticks","ticks":10,"timeout_ms":5000,"console":"step 10"}"#),
    Some(GameRequestKind::Wait(GameWaitRequest {
      until: GameWaitUntil::Ticks { ticks: 10 },
      timeout_ms: Some(5000),
      console: Some(String::from("step 10")),
    }))
  );
  assert_eq!(
    wait(r#"{"id":"3","kind":"wait","goal":"game_seconds","seconds":90.5}"#),
    Some(GameRequestKind::Wait(request(GameWaitUntil::GameSeconds {
      seconds: 90.5
    })))
  );
  assert_eq!(
    wait(r#"{"id":"4","kind":"wait","goal":"log","text":"Game loop paused"}"#),
    Some(GameRequestKind::Wait(request(GameWaitUntil::Log {
      text: String::from("Game loop paused")
    })))
  );
  assert_eq!(
    wait(r#"{"id":"8","kind":"wait","goal":"flow","flow":"playing","console":"start all"}"#),
    Some(GameRequestKind::Wait(GameWaitRequest {
      until: GameWaitUntil::Flow {
        flow: GameWaitFlow::Playing
      },
      timeout_ms: None,
      console: Some(String::from("start all")),
    }))
  );
  assert_eq!(
    wait(r#"{"id":"9","kind":"wait","goal":"flow","flow":"lobby"}"#),
    None,
    "a flow the game has no stage of"
  );
  assert_eq!(wait(r#"{"id":"5","kind":"wait","goal":"dawn"}"#), None);
  assert_eq!(
    wait(r#"{"id":"6","kind":"wait","goal":"tick"}"#),
    None,
    "a tick wait needs its tick"
  );

  let line: String = serde_json::to_string(&GameRequest {
    id: String::from("7"),
    kind: GameRequestKind::Wait(GameWaitRequest {
      timeout_ms: Some(30_000),
      ..request(GameWaitUntil::Ticks { ticks: 3 })
    }),
  })
  .expect("it serializes");

  assert_eq!(
    line,
    r#"{"id":"7","kind":"wait","goal":"ticks","ticks":3,"timeout_ms":30000}"#
  );
}

#[test]
fn reads_input_steps_by_type_with_optional_fields_defaulted() {
  assert_eq!(
    GameRequest::parse(
      r#"{"id":"6","kind":"input","inputs":[{"type":"press","key":"Grave"},{"type":"wait","ms":100},
      {"type":"text","text":"help"},{"type":"move","dx":5,"dy":-2},{"type":"click","x":10,"y":20}]}"#
    )
    .map(|request| request.kind),
    Some(GameRequestKind::Input {
      inputs: vec![
        GameInput::Press {
          key: String::from("Grave")
        },
        GameInput::Wait { ms: 100 },
        GameInput::Text {
          text: String::from("help")
        },
        GameInput::Move {
          dx: 5.0,
          dy: -2.0,
          x: None,
          y: None
        },
        GameInput::Click {
          x: 10.0,
          y: 20.0,
          button: None
        },
      ]
    })
  );
  assert_eq!(
    GameRequest::parse(r#"{"id":"7","kind":"input","inputs":[{"type":"jump"}]}"#),
    None
  );
}

#[test]
fn refuses_an_argument_an_input_step_of_its_type_does_not_take() {
  assert_eq!(
    refuse_line(r#"{"id":"1","kind":"input","inputs":[{"type":"press","key":"W","ms":2000}]}"#),
    "a 'input' request is not one this game takes: unknown field `ms`, expected `key`",
    "a press is a tap, never a hold of the time asked"
  );
}

#[test]
fn reads_held_buttons_a_drag_and_a_move_that_places_the_pointer() {
  assert_eq!(
    GameRequest::parse(
      r#"{"id":"9","kind":"input","inputs":[{"type":"mouse_down","x":1,"y":2,"button":"right"},
      {"type":"mouse_up","x":3,"y":4},{"type":"drag","x":10,"y":20,"to_x":30,"to_y":40},
      {"type":"drag","x":0,"y":0,"to_x":5,"to_y":5,"button":"middle","ms":120},{"type":"move","x":7,"y":8}]}"#
    )
    .map(|request| request.kind),
    Some(GameRequestKind::Input {
      inputs: vec![
        GameInput::MouseDown {
          x: 1.0,
          y: 2.0,
          button: Some(String::from("right"))
        },
        GameInput::MouseUp {
          x: 3.0,
          y: 4.0,
          button: None
        },
        GameInput::Drag {
          x: 10.0,
          y: 20.0,
          to_x: 30.0,
          to_y: 40.0,
          button: None,
          ms: None
        },
        GameInput::Drag {
          x: 0.0,
          y: 0.0,
          to_x: 5.0,
          to_y: 5.0,
          button: Some(String::from("middle")),
          ms: Some(120)
        },
        GameInput::Move {
          dx: 0.0,
          dy: 0.0,
          x: Some(7.0),
          y: Some(8.0)
        },
      ]
    })
  );
  assert_eq!(
    GameRequest::parse(r#"{"id":"10","kind":"input","inputs":[{"type":"drag","x":1,"y":2}]}"#),
    None,
    "a drag needs where it ends"
  );
}

#[test]
fn reads_a_turn_with_its_time_defaulted_and_writes_it_back_without_one() {
  assert_eq!(
    GameRequest::parse(
      r#"{"id":"11","kind":"input","inputs":[{"type":"turn","dx":628},{"type":"turn","dy":-40,"ms":1000}]}"#
    )
    .map(|request| request.kind),
    Some(GameRequestKind::Input {
      inputs: vec![
        GameInput::Turn {
          dx: 628.0,
          dy: 0.0,
          ms: None
        },
        GameInput::Turn {
          dx: 0.0,
          dy: -40.0,
          ms: Some(1000)
        },
      ]
    })
  );

  let line: String = serde_json::to_string(&GameInput::Turn {
    dx: 5.0,
    dy: 0.0,
    ms: None,
  })
  .expect("it serializes");

  assert_eq!(line, r#"{"type":"turn","dx":5.0,"dy":0.0}"#);
}

#[test]
fn refuses_a_count_past_the_most_or_no_number_and_a_place_that_is_no_number() {
  let turn = |dx: f32, dy: f32| GameInput::Turn { dx, dy, ms: None };
  let jump = |dx: f32, dy: f32| GameInput::Move {
    dx,
    dy,
    x: None,
    y: None,
  };

  for input in [
    turn(GameInput::MOST_COUNTS + 1.0, 0.0),
    turn(0.0, -f32::INFINITY),
    jump(f32::NAN, 0.0),
    jump(0.0, -GameInput::MOST_COUNTS * 10.0),
  ] {
    assert!(
      input
        .check()
        .is_some_and(|reason| reason.starts_with("a mouse count of ")),
      "{input:?}"
    );
  }

  for input in [
    GameInput::Move {
      dx: 0.0,
      dy: 0.0,
      x: Some(f32::INFINITY),
      y: Some(0.0),
    },
    GameInput::Click {
      x: 1.0,
      y: f32::NAN,
      button: None,
    },
    GameInput::Drag {
      x: 0.0,
      y: 0.0,
      to_x: f32::INFINITY,
      to_y: 0.0,
      button: None,
      ms: None,
    },
    GameInput::Wheel { dy: f32::NAN },
  ] {
    assert!(input.check().is_some(), "{input:?}");
  }

  for input in [
    turn(GameInput::MOST_COUNTS, -GameInput::MOST_COUNTS),
    jump(-628.0, 40.0),
    GameInput::Press { key: String::from("W") },
  ] {
    assert_eq!(input.check(), None, "{input:?}");
  }
}

#[test]
fn refuses_a_console_line_typed_text_or_key_name_past_its_length_counted_in_characters() {
  let console = |line: String| GameRequestKind::Console { line }.check();
  let wait = |line: String| {
    GameRequestKind::Wait(GameWaitRequest {
      until: GameWaitUntil::Ticks { ticks: 1 },
      timeout_ms: None,
      console: Some(line),
    })
    .check()
  };
  let text = |text: String| GameInput::Text { text }.check();
  let keys = |key: String| {
    [
      GameInput::Press { key: key.clone() },
      GameInput::Down { key: key.clone() },
      GameInput::Up { key },
    ]
    .map(|input| input.check())
  };
  let line_past: Option<String> = Some(format!(
    "a console line of {} characters is past the {} one may be",
    GameRequestKind::MOST_LINE_CHARS + 1,
    GameRequestKind::MOST_LINE_CHARS
  ));
  let key_past: Option<String> = Some(format!(
    "a key name of {} characters is past the {} a key's name may be",
    GameInput::MOST_KEY_CHARS + 1,
    GameInput::MOST_KEY_CHARS
  ));

  assert_eq!(console("x".repeat(GameRequestKind::MOST_LINE_CHARS)), None);
  assert_eq!(console("x".repeat(GameRequestKind::MOST_LINE_CHARS + 1)), line_past);
  assert_eq!(wait("x".repeat(GameRequestKind::MOST_LINE_CHARS)), None);
  assert_eq!(wait("x".repeat(GameRequestKind::MOST_LINE_CHARS + 1)), line_past);
  assert_eq!(text("x".repeat(GameInput::MOST_TEXT_CHARS)), None);
  assert_eq!(
    text("x".repeat(GameInput::MOST_TEXT_CHARS + 1)),
    Some(format!(
      "a typed text of {} characters is past the {} a text step may type",
      GameInput::MOST_TEXT_CHARS + 1,
      GameInput::MOST_TEXT_CHARS
    ))
  );
  assert_eq!(keys("x".repeat(GameInput::MOST_KEY_CHARS)), [None, None, None]);
  assert_eq!(
    keys("x".repeat(GameInput::MOST_KEY_CHARS + 1)),
    [key_past.clone(), key_past.clone(), key_past]
  );

  // A multi-byte character counts as one, as a find's text counts them.
  assert_eq!(console("ы".repeat(GameRequestKind::MOST_LINE_CHARS)), None);
  assert_eq!(wait("ы".repeat(GameRequestKind::MOST_LINE_CHARS)), None);
  assert_eq!(text("ы".repeat(GameInput::MOST_TEXT_CHARS)), None);
  assert_eq!(keys("ы".repeat(GameInput::MOST_KEY_CHARS)), [None, None, None]);
}

#[test]
fn counts_each_steps_length_as_the_game_lays_it_out() {
  let drag = |ms: Option<u64>| GameInput::Drag {
    x: 0.0,
    y: 0.0,
    to_x: 1.0,
    to_y: 1.0,
    button: None,
    ms,
  };

  assert_eq!(
    GameInput::Press { key: String::from("W") }.get_length(),
    GameInput::PRESS
  );
  assert_eq!(GameInput::Wait { ms: 7 }.get_length(), Duration::from_millis(7));
  assert_eq!(
    GameInput::Turn {
      dx: 1.0,
      dy: 0.0,
      ms: None
    }
    .get_length(),
    GameInput::TURN
  );
  assert_eq!(drag(Some(100)).get_length(), Duration::from_millis(150));
  assert_eq!(
    drag(Some(1)).get_length(),
    GameInput::DRAG_STEP * 3,
    "a drag shorter than a step still moves a step apart"
  );
  assert_eq!(GameInput::Wheel { dy: 1.0 }.get_length(), Duration::ZERO);

  let longest: u64 = u64::try_from(GameInput::LONGEST.as_millis()).expect("it fits");
  let wait = |ms: u64| GameInput::Wait { ms };

  assert_eq!(
    GameRequestKind::Input {
      inputs: vec![wait(longest)]
    }
    .check(),
    None
  );
  assert!(
    GameRequestKind::Input {
      inputs: vec![wait(longest), wait(1)]
    }
    .check()
    .is_some()
  );
  assert!(
    GameRequestKind::Input {
      inputs: vec![wait(u64::MAX), wait(u64::MAX)]
    }
    .check()
    .is_some(),
    "lengths no instant holds are refused, never added past their range"
  );
}

#[test]
fn writes_a_move_naming_no_place_without_one() {
  let line: String = serde_json::to_string(&GameInput::Move {
    dx: 5.0,
    dy: -2.0,
    x: None,
    y: None,
  })
  .expect("it serializes");

  assert_eq!(line, r#"{"type":"move","dx":5.0,"dy":-2.0}"#);
}

#[test]
fn writes_a_request_as_one_flat_object() {
  let line: String = serde_json::to_string(&GameRequest {
    id: String::from("1"),
    kind: GameRequestKind::Capture {
      mode: GameCaptureMode::Clean,
    },
  })
  .expect("it serializes");

  assert_eq!(line, r#"{"id":"1","kind":"capture","mode":"clean"}"#);
}

#[test]
fn a_capture_defaults_to_tools_and_reads_its_mode() {
  assert_eq!(
    GameRequest::parse(r#"{"id":"1","kind":"capture"}"#).map(|request| request.kind),
    Some(GameRequestKind::Capture {
      mode: GameCaptureMode::Tools
    }),
    "the presented frame, how an agent reads a panel"
  );
  assert_eq!(
    GameRequest::parse(r#"{"id":"1","kind":"capture","mode":"clean"}"#).map(|request| request.kind),
    Some(GameRequestKind::Capture {
      mode: GameCaptureMode::Clean
    })
  );
  assert_eq!(
    GameRequest::parse(r#"{"id":"1","kind":"capture","mode":"jpeg"}"#),
    None,
    "no mode but the two"
  );
}

#[test]
fn tells_an_answer_from_an_event_and_skips_anything_else() {
  let digest: Option<GameDescriptionDigest> = GameDescriptionDigest::parse("04eef5df12975628").ok();

  assert_eq!(
    GameLine::parse(r#"{"event":"ready","level":"zaton","description_digest":"04eef5df12975628","development":true}"#),
    digest.map(|description_digest| GameLine::Event(GameEvent::Ready {
      level: Some(String::from("zaton")),
      description_digest,
      is_development: true,
    }))
  );
  assert_eq!(
    GameLine::parse(r#"{"event":"ready","level":null,"description_digest":"04eef5df12975628","development":false}"#),
    digest.map(|description_digest| GameLine::Event(GameEvent::Ready {
      level: None,
      description_digest,
      is_development: false,
    })),
    "ready on the menu, no game started, in a release run"
  );

  for line in [
    r#"{"event":"ready","level":"zaton"}"#,
    r#"{"event":"ready","level":"zaton","description_digest":"04eef5df12975628"}"#,
    r#"{"event":"ready","level":"zaton","development":true}"#,
  ] {
    assert_eq!(GameLine::parse(line), None, "a ready says its digest and level: {line}");
  }

  assert_eq!(
    GameLine::parse(r#"{"id":"2","ok":true,"result":{"tick":5}}"#),
    Some(GameLine::Response(GameResponse::succeed("2", json!({ "tick": 5 }))))
  );
  assert_eq!(
    GameLine::parse(r#"{"id":"2","ok":false,"error":"no frame"}"#),
    Some(GameLine::Response(GameResponse::fail("2", "no frame")))
  );
  assert_eq!(GameLine::parse("[2026] a stray line"), None);
}

#[test]
fn writes_a_ready_event_and_an_attach_file_with_the_digest_as_its_digits_and_the_runs_level() {
  let digest: GameDescriptionDigest = GameDescriptionDigest::parse("04eef5df12975628").expect("sixteen digits");
  let ready: GameEvent = GameEvent::Ready {
    level: Some(String::from("zaton")),
    description_digest: digest,
    is_development: false,
  };
  let attach: GameAttach = GameAttach {
    port: 4100,
    token: String::from("token"),
    process: 7,
    description_digest: digest,
    is_development: true,
  };

  assert_eq!(
    serde_json::to_value(&ready).expect("written"),
    json!({ "event": "ready", "level": "zaton", "description_digest": "04eef5df12975628", "development": false })
  );
  assert_eq!(digest.to_string(), "04eef5df12975628", "written as it displays");
  assert_eq!(
    serde_json::to_value(&attach).expect("written"),
    json!({
      "port": 4100, "token": "token", "process": 7, "description_digest": "04eef5df12975628", "development": true
    })
  );
  assert_eq!(
    serde_json::from_value::<GameAttach>(serde_json::to_value(&attach).expect("written")).expect("read"),
    attach
  );

  for file in [
    r#"{"port":4100,"token":"token","process":7,"development":true}"#,
    r#"{"port":4100,"token":"token","process":7,"description_digest":"04eef5df12975628"}"#,
  ] {
    assert!(
      serde_json::from_str::<GameAttach>(file).is_err(),
      "an attach file says its digest and level: {file}"
    );
  }

  assert!(
    serde_json::from_str::<GameAttach>(
      r#"{"port":1,"token":"t","process":7,"description_digest":"12","development":true}"#
    )
    .is_err(),
    "a digest is sixteen hexadecimal digits"
  );
  assert!(GameDescriptionDigest::parse("04eef5df1297562g").is_err());
}

#[test]
fn asks_for_the_description_and_carries_it_back_as_written_with_the_runs_level_beside_it() {
  let description: GameDescription = GameDescription::new(
    GameLaunchDescription {
      options: Vec::new(),
      verbs: Vec::new(),
    },
    GameConsoleDescription { commands: Vec::new() },
  );
  let described: GameDescribeResult = GameDescribeResult {
    description: description.clone(),
    is_development: false,
  };
  let request: GameRequest = GameRequest::parse(r#"{"id":"4","kind":"describe"}"#).expect("a request line");
  let answer: String = serde_json::to_string(&GameResponse::succeed(
    "4",
    serde_json::to_value(&described).expect("written"),
  ))
  .expect("written");

  assert_eq!(request.kind, GameRequestKind::Describe);
  assert_eq!(request.kind.check(), None);
  assert_eq!(
    serde_json::to_string(&request).expect("written"),
    r#"{"id":"4","kind":"describe"}"#
  );

  let Some(GameLine::Response(response)) = GameLine::parse(&answer) else {
    panic!("an answer: {answer}");
  };
  let result: Value = response.result.expect("a result");

  assert_eq!(
    result,
    json!({ "description": serde_json::to_value(&description).expect("written"), "development": false }),
    "the description whole, as `help --json` prints it, the run's level beside it"
  );
  assert_eq!(
    serde_json::from_value::<GameDescribeResult>(result).expect("a description and a level"),
    described
  );
  assert_eq!(
    GameDescriptionDigest::of(&described.description),
    GameDescriptionDigest::of(&description),
    "the digest is the description's alone, one per build"
  );
}

#[test]
fn checks_a_command_requests_shape_alone_leaving_its_name_and_values_to_the_game() {
  let check = |name: &str, values: Value| {
    GameRequestKind::Command {
      name: String::from(name),
      values,
    }
    .check()
  };

  assert_eq!(check("camera pose", json!({ "position": [1, 2, 3] })), None);
  assert_eq!(
    check("camera pose", json!({ "position": [1e39, 0, 0], "camera": "free" })),
    None,
    "a value past its bounds and a name the command takes not are the game's to refuse"
  );
  assert_eq!(check("no such", json!({})), None, "so is a command it offers not");
  assert_eq!(
    check("camera pose", json!([1, 2, 3])).as_deref(),
    Some("camera pose's arguments must be an object")
  );
  assert_eq!(
    check(" ", json!({})).as_deref(),
    Some("a command request names the command it runs")
  );
  assert!(
    check(&"x".repeat(GameRequestKind::MOST_LINE_CHARS + 1), json!({}))
      .is_some_and(|reason| reason.contains("past the 32768")),
    "a name past a line's bound"
  );
  assert!(
    check("say", json!({ "text": "x".repeat(GameRequestKind::MOST_LINE_CHARS) }))
      .is_some_and(|reason| reason.starts_with("say's arguments written are 32779 characters")),
    "values written past a line's bound"
  );
}
