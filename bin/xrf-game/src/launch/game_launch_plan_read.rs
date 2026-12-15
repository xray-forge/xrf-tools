use std::num::NonZeroU64;
use std::path::Path;

use xrf_game_movement::MovementMode;
use xrf_game_state::GameFileSystem;

use crate::arguments::game_arguments::GameArguments;
use crate::arguments::game_verb_argument::GameVerbArgument;
use crate::launch::game_launch_endpoint::GameLaunchEndpoint;
use crate::launch::game_launch_plan::GameLaunchPlan;
use crate::launch::game_launch_run::GameLaunchRun;
use crate::launch::game_replay_mode::GameReplayMode;
use crate::launch::game_replay_plan::GameReplayPlan;
use crate::launch::game_window_options::GameWindowOptions;

impl GameLaunchPlan {
  /// Reads parsed `arguments` into the plan, the one judge of which options go together. The `help` verb answers
  /// whatever else is named, as `--help` does. Refusals name options as a bridge's `game_start` names them.
  ///
  /// # Errors
  ///
  /// Refuses, saying why: a headless run beside what only a window, a bridge, the settings or a shader export serve,
  /// or with no replay run to its end; a replay recorded again into its own file, saves loaded back every no tick or
  /// beside a replay recorded again, whose partings are expected, a save, spawn, mode or seed beside a replay, which
  /// takes them from its recording; a spawn or seed beside a save, which names its own; a replay's option with no
  /// replay; a seed, record or pause with no game started; or a spawn that names none of the spawns directory.
  pub fn read(arguments: GameArguments) -> Result<Self, String> {
    if let Some(GameVerbArgument::Help { json }) = arguments.verb {
      return Ok(Self {
        root: arguments.root,
        run: GameLaunchRun::Help { is_json: json },
      });
    }

    if let Some(refusal) = Self::check_headless(&arguments).or_else(|| match &arguments.replay {
      Some(replay) => Self::check_replay(&arguments, replay),
      None => Self::check_without_replay(&arguments),
    }) {
      return Err(refusal);
    }

    let GameArguments {
      root,
      start,
      load,
      headless,
      mcp,
      listen,
      mode,
      preset,
      seed,
      record,
      replay,
      fast_forward,
      exit_at_end,
      save_every,
      paused,
      window_input,
      draw_hidden,
      export_shaders,
      sets,
      verb: _,
    } = arguments;
    let mode: MovementMode = MovementMode::from(mode.unwrap_or_default());
    let window: GameWindowOptions = GameWindowOptions {
      endpoint: if mcp {
        Some(GameLaunchEndpoint::Streams)
      } else if listen {
        Some(GameLaunchEndpoint::Listen)
      } else {
        None
      },
      window_input: window_input.unwrap_or_default(),
      is_drawn_hidden: draw_hidden,
      preset,
      sets,
    };
    let run: GameLaunchRun = match (export_shaders, replay) {
      (Some(directory), _) if !headless => GameLaunchRun::ExportShaders { directory },
      (_, Some(file)) => {
        let replay: GameReplayPlan = GameReplayPlan {
          file,
          mode: match (record, save_every.and_then(NonZeroU64::new)) {
            (Some(file), _) => GameReplayMode::RecordAgain(file),
            (None, Some(every)) => GameReplayMode::SaveEvery(every),
            (None, None) => GameReplayMode::Compare,
          },
          is_fast_forward: fast_forward,
        };

        if headless {
          GameLaunchRun::Verify(replay)
        } else {
          GameLaunchRun::Replay {
            replay,
            is_exit_at_end: exit_at_end,
            is_paused: paused,
            window,
          }
        }
      }
      (_, None) => match (load, start) {
        (Some(file), _) => GameLaunchRun::Load {
          file,
          record,
          is_paused: paused,
          mode,
          window,
        },
        (None, Some(spawn)) => {
          if let Some(reason) = GameFileSystem::check_spawn_name(&spawn) {
            return Err(reason);
          }

          GameLaunchRun::Start {
            spawn,
            seed,
            record,
            is_paused: paused,
            mode,
            window,
          }
        }
        (None, None) => GameLaunchRun::Menu { mode, window },
      },
    };

    Ok(Self { root, run })
  }

  /// Returns why a headless run cannot go with the other options, if it is one and they conflict: an option of a
  /// window, a bridge, the settings, a pause or a shader export, which a run that replays to its end with nothing
  /// presenting it has none of, or a missing replay or end.
  fn check_headless(arguments: &GameArguments) -> Option<String> {
    if !arguments.headless {
      return None;
    }

    let refused: Option<String> = [
      ("mcp", "it serves no bridge", arguments.mcp),
      ("listen", "it serves no bridge", arguments.listen),
      ("paused", "it replays to its end unheld", arguments.paused),
      ("window_input", "it opens no window", arguments.window_input.is_some()),
      ("draw_hidden", "it opens no window", arguments.draw_hidden),
      ("preset", "it reads no settings", arguments.preset.is_some()),
      ("set", "it reads no settings", !arguments.sets.is_empty()),
      ("export_shaders", "it draws nothing", arguments.export_shaders.is_some()),
    ]
    .into_iter()
    .find(|(_, _, is_named)| *is_named)
    .map(|(name, reason, _)| format!("'{name}' cannot go with 'headless': {reason}"));

    if refused.is_some() {
      return refused;
    }

    if arguments.replay.is_none() {
      return Some(String::from("'headless' is of a replay: name its 'replay' too"));
    }

    (!arguments.exit_at_end).then(|| String::from("'headless' runs a replay to its end: name its 'exit_at_end' too"))
  }

  /// Returns why a replay of `replay` conflicts with the other options, if it does.
  fn check_replay(arguments: &GameArguments, replay: &Path) -> Option<String> {
    if arguments.record.as_deref() == Some(replay) {
      return Some(String::from(
        "'replay' and 'record' name the same file: a replay is recorded again into a new file",
      ));
    }

    if arguments.save_every == Some(0) {
      return Some(String::from("'save_every' counts ticks from 1"));
    }

    if arguments.save_every.is_some() && arguments.record.is_some() {
      return Some(String::from(
        "'save_every' cannot go with 'record': a replay recorded again takes any digest, so its saves would prove \
         nothing",
      ));
    }

    if arguments.load.is_some() {
      return Some(String::from(
        "'load' cannot go with 'replay': a replay starts as its recording did",
      ));
    }

    [
      ("spawn", arguments.start.is_some()),
      ("mode", arguments.mode.is_some()),
      ("seed", arguments.seed.is_some()),
    ]
    .into_iter()
    .find(|(_, is_named)| *is_named)
    .map(|(name, _)| {
      format!("'{name}' cannot go with 'replay': a replay takes its spawn, seed and mode from its recording")
    })
  }

  /// Returns why an option given with no replay needs one, or a game started at once, or names what a save names, if
  /// so.
  fn check_without_replay(arguments: &GameArguments) -> Option<String> {
    let is_load_named: bool = arguments.load.is_some();
    let is_spawn_named: bool = arguments.start.is_some();

    if is_load_named {
      let named: Option<String> = [
        ("spawn", "its spawn", is_spawn_named),
        ("seed", "its seed", arguments.seed.is_some()),
      ]
      .into_iter()
      .find(|(_, _, is_named)| *is_named)
      .map(|(name, own, _)| format!("'{name}' cannot go with 'load': the save names {own}"));

      if named.is_some() {
        return named;
      }
    }

    let replays: Option<String> = [
      ("fast_forward", arguments.fast_forward),
      ("exit_at_end", arguments.exit_at_end),
      ("save_every", arguments.save_every.is_some()),
    ]
    .into_iter()
    .find(|(_, is_named)| *is_named)
    .map(|(name, _)| format!("'{name}' is of a replay: name its 'replay' too"));

    if replays.is_some() || is_spawn_named || is_load_named {
      return replays;
    }

    [
      ("seed", arguments.seed.is_some()),
      ("record", arguments.record.is_some()),
      ("paused", arguments.paused),
    ]
    .into_iter()
    .find(|(_, is_named)| *is_named)
    .map(|(name, _)| format!("'{name}' is of the game started at once: name its 'spawn' or 'load' too"))
  }
}
