use crate::launch::game_launch_options::GameLaunchOptions;

/// The recording every headless start replays.
const REPLAY: &str = "a.jsonl";

/// Returns a headless start replaying [`REPLAY`] to its end, the least a headless run takes.
fn headless() -> GameLaunchOptions<'static> {
  GameLaunchOptions {
    replay: Some(REPLAY),
    is_exit_at_end: true,
    is_headless: true,
    ..GameLaunchOptions::default()
  }
}

#[test]
fn takes_a_headless_replay_to_its_end_fast_forwarded_recorded_again_or_saved_along_the_way() {
  for options in [
    headless(),
    GameLaunchOptions {
      is_fast_forward: true,
      ..headless()
    },
    GameLaunchOptions {
      record: Some("b.jsonl"),
      ..headless()
    },
    GameLaunchOptions {
      save_every: Some(100),
      ..headless()
    },
  ] {
    assert_eq!(options.check(), None, "{options:?}");
  }
}

#[test]
fn refuses_beside_a_headless_run_each_option_of_a_window_a_bridge_the_settings_or_a_pause_saying_why() {
  for (options, refusal) in [
    (
      GameLaunchOptions {
        is_mcp: true,
        ..headless()
      },
      "'mcp' cannot go with 'headless': it serves no bridge",
    ),
    (
      GameLaunchOptions {
        is_listen: true,
        ..headless()
      },
      "'listen' cannot go with 'headless': it serves no bridge",
    ),
    (
      GameLaunchOptions {
        is_paused: true,
        ..headless()
      },
      "'paused' cannot go with 'headless': it replays to its end unheld",
    ),
    (
      GameLaunchOptions {
        is_window_input_named: true,
        ..headless()
      },
      "'window_input' cannot go with 'headless': it opens no window",
    ),
    (
      GameLaunchOptions {
        is_draw_hidden: true,
        ..headless()
      },
      "'draw_hidden' cannot go with 'headless': it opens no window",
    ),
    (
      GameLaunchOptions {
        is_preset_named: true,
        ..headless()
      },
      "'preset' cannot go with 'headless': it reads no settings",
    ),
    (
      GameLaunchOptions {
        is_set_named: true,
        ..headless()
      },
      "'set' cannot go with 'headless': it reads no settings",
    ),
    (
      GameLaunchOptions {
        is_export_shaders: true,
        ..headless()
      },
      "'export_shaders' cannot go with 'headless': it draws nothing",
    ),
  ] {
    assert_eq!(options.check().as_deref(), Some(refusal), "{options:?}");
  }
}

#[test]
fn needs_beside_a_headless_run_a_replay_and_its_end_saying_which() {
  assert_eq!(
    GameLaunchOptions {
      replay: None,
      ..headless()
    }
    .check()
    .as_deref(),
    Some("'headless' is of a replay: name its 'replay' too")
  );
  assert_eq!(
    GameLaunchOptions {
      is_exit_at_end: false,
      ..headless()
    }
    .check()
    .as_deref(),
    Some("'headless' runs a replay to its end: name its 'exit_at_end' too")
  );
  // Past its own rules, a headless replay meets every replay's.
  assert_eq!(
    GameLaunchOptions {
      is_spawn_named: true,
      ..headless()
    }
    .check()
    .as_deref(),
    Some("'spawn' cannot go with 'replay': a replay takes its spawn, seed and mode from its recording")
  );
}

#[test]
fn takes_the_options_of_a_window_or_a_bridge_beside_a_run_that_is_not_headless() {
  assert_eq!(
    GameLaunchOptions {
      is_headless: false,
      is_mcp: true,
      is_window_input_named: true,
      is_draw_hidden: true,
      is_preset_named: true,
      is_set_named: true,
      ..headless()
    }
    .check(),
    None
  );
}
