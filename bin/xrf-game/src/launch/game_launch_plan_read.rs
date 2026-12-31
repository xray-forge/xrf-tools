use std::num::NonZeroU64;

use xrf_game_movement::MovementMode;
use xrf_game_objects::EntityName;
use xrf_game_server::{GameStartArguments as GameStartWords, GameStartCommand};
use xrf_game_state::TimeToKillRequest;

use crate::arguments::game_arguments::GameArguments;
use crate::arguments::game_verb_argument::GameVerbArgument;
use crate::arguments::verb::game_console_arguments::GameConsoleArguments;
use crate::arguments::verb::game_load_arguments::GameLoadArguments;
use crate::arguments::verb::game_recording_arguments::GameRecordingArguments;
use crate::arguments::verb::game_replay_arguments::GameReplayArguments;
use crate::arguments::verb::game_start_arguments::GameStartArguments;
use crate::arguments::verb::game_time_to_kill_arguments::GameTimeToKillArguments;
use crate::launch::game_console_plan::GameConsolePlan;
use crate::launch::game_import_xray_definitions_plan::GameImportXrayDefinitionsPlan;
use crate::launch::game_launch_answer::GameLaunchAnswer;
use crate::launch::game_launch_plan::GameLaunchPlan;
use crate::launch::game_launch_run::GameLaunchRun;
use crate::launch::game_model_import_mode::GameModelImportMode;
use crate::launch::game_replay_mode::GameReplayMode;
use crate::launch::game_replay_plan::GameReplayPlan;
use crate::launch::windowed::game_development_option::GameDevelopmentOption;
use crate::launch::windowed::game_window_options::GameWindowOptions;
use crate::launch::windowed::game_windowed_plan::GameWindowedPlan;
use crate::launch::windowed::game_windowed_start::GameWindowedStart;

impl GameLaunchPlan {
  /// Reads parsed `arguments` into the plan; the bare command line opens a window on the menu.
  ///
  /// Clap already refuses an option that a verb does not take. The reasons here name options as the bridge's
  /// `game_start` does.
  ///
  /// # Errors
  ///
  /// Returns the reason for a development option outside a development run (`GameDevelopmentOption`), a refused
  /// recording (`read_recording`), or `start` words that the console refuses.
  pub fn read(arguments: GameArguments) -> Result<Self, String> {
    Ok(match arguments.verb {
      None => Self::Run(GameLaunchRun::Windowed(Self::read_menu(arguments)?)),
      Some(GameVerbArgument::Start(arguments)) => Self::Run(GameLaunchRun::Windowed(Self::read_start(arguments)?)),
      Some(GameVerbArgument::Load(arguments)) => Self::Run(GameLaunchRun::Windowed(Self::read_load(arguments)?)),
      Some(GameVerbArgument::Replay(arguments)) => Self::Run(GameLaunchRun::Windowed(Self::read_replay(arguments)?)),
      Some(GameVerbArgument::Verify(arguments)) => Self::Run(GameLaunchRun::Verify {
        replay: Self::read_recording(&arguments.recording, true)?,
        tree: arguments.recording.tree.into(),
      }),
      Some(GameVerbArgument::Console(arguments)) => Self::Run(GameLaunchRun::Console(Self::read_console(arguments))),
      Some(GameVerbArgument::RunScenarios(arguments)) => Self::Run(GameLaunchRun::RunScenarios {
        tree: arguments.tree.into(),
        paths: arguments.paths,
        names: arguments.names,
        is_json: arguments.json,
      }),
      Some(GameVerbArgument::ValidateConfigs(arguments)) => Self::Run(GameLaunchRun::ValidateConfigs {
        tree: arguments.tree.into(),
        is_json: arguments.json,
      }),
      Some(GameVerbArgument::TimeToKill(arguments)) => Self::Run(Self::read_time_to_kill(arguments)),
      Some(GameVerbArgument::ImportXrayDefinitions(arguments)) => {
        Self::Run(GameLaunchRun::ImportXrayDefinitions(GameImportXrayDefinitionsPlan {
          tree: arguments.tree.into(),
          directory: arguments.directory,
          spawn: arguments.spawn,
          is_forced: arguments.force,
          models: match (arguments.models, arguments.no_models) {
            (true, _) => GameModelImportMode::Always,
            (_, true) => GameModelImportMode::Never,
            _ => GameModelImportMode::Auto,
          },
        }))
      }
      Some(GameVerbArgument::ExportShaders(arguments)) => Self::Answer(GameLaunchAnswer::ExportShaders {
        directory: arguments.directory,
        tree: arguments.tree.into(),
      }),
      Some(GameVerbArgument::ExportSchemas(arguments)) => Self::Answer(GameLaunchAnswer::ExportSchemas {
        directory: arguments.directory,
      }),
      Some(GameVerbArgument::Help { json }) => Self::Answer(GameLaunchAnswer::Help { is_json: json }),
    })
  }

  /// Reads the guns, the target and its gear of `time-to-kill`.
  fn read_time_to_kill(arguments: GameTimeToKillArguments) -> GameLaunchRun {
    let GameTimeToKillArguments {
      weapons,
      target,
      visual,
      wearing,
      every_armor,
      zones,
      json,
      tree,
    } = arguments;
    let read = |name: &String| EntityName::new(name);

    GameLaunchRun::TimeToKill {
      tree: tree.into(),
      request: TimeToKillRequest {
        weapons: weapons.iter().map(read).collect(),
        target: target.as_ref().map(read),
        visual,
        worn: wearing
          .iter()
          .map(|worn| {
            worn
              .split(',')
              .filter(|item| !item.trim().is_empty())
              .map(EntityName::new)
              .collect()
          })
          .collect(),
        is_every_armor: every_armor,
        zones,
      },
      is_json: json,
    }
  }

  /// Reads the bare command line, which opens a window on the menu.
  fn read_menu(arguments: GameArguments) -> Result<GameWindowedPlan, String> {
    let window: GameWindowOptions = arguments.window.into();

    GameDevelopmentOption::Mode.check(arguments.mode.is_some(), &window)?;

    Ok(GameWindowedPlan {
      tree: arguments.tree.into(),
      start: GameWindowedStart::Menu {
        mode: MovementMode::from(arguments.mode.unwrap_or_default()),
      },
      window,
    })
  }

  /// Reads `start`. Its seed is read as the word of the console's `start`, and its options are the arguments that the
  /// console takes by name.
  fn read_start(arguments: GameStartArguments) -> Result<GameWindowedPlan, String> {
    let window: GameWindowOptions = arguments.window.into();

    GameDevelopmentOption::Paused.check(arguments.paused, &window)?;
    GameDevelopmentOption::Mode.check(arguments.mode.is_some(), &window)?;

    let words: Vec<&str> = arguments.seed.as_deref().into_iter().collect();
    let start: GameStartWords = GameStartWords {
      game: arguments.game,
      actor: arguments.actor,
      loadout: arguments.loadout,
      difficulties: arguments.difficulty,
      facts: arguments.fact,
      ..GameStartCommand::read_words(&words).map_err(|refusal| refusal.to_string())?
    };

    Ok(GameWindowedPlan {
      tree: arguments.tree.into(),
      start: GameWindowedStart::Start {
        options: start.try_into()?,
        record: arguments.record,
        is_paused: arguments.paused,
        mode: MovementMode::from(arguments.mode.unwrap_or_default()),
      },
      window,
    })
  }

  /// Reads `load`.
  fn read_load(arguments: GameLoadArguments) -> Result<GameWindowedPlan, String> {
    let window: GameWindowOptions = arguments.window.into();

    GameDevelopmentOption::Paused.check(arguments.paused, &window)?;
    GameDevelopmentOption::Mode.check(arguments.mode.is_some(), &window)?;

    Ok(GameWindowedPlan {
      tree: arguments.tree.into(),
      start: GameWindowedStart::Load {
        file: arguments.file,
        record: arguments.record,
        is_paused: arguments.paused,
        mode: MovementMode::from(arguments.mode.unwrap_or_default()),
      },
      window,
    })
  }

  /// Reads `replay`.
  fn read_replay(arguments: GameReplayArguments) -> Result<GameWindowedPlan, String> {
    let window: GameWindowOptions = arguments.window.into();

    GameDevelopmentOption::Paused.check(arguments.paused, &window)?;

    Ok(GameWindowedPlan {
      start: GameWindowedStart::Replay {
        replay: Self::read_recording(&arguments.recording, arguments.fast_forward)?,
        is_exit_at_end: arguments.exit_at_end,
        is_paused: arguments.paused,
      },
      tree: arguments.recording.tree.into(),
      window,
    })
  }

  /// Reads `console`.
  fn read_console(arguments: GameConsoleArguments) -> GameConsolePlan {
    GameConsolePlan {
      tree: arguments.tree.into(),
      // `-` names standard input, as in Unix tools.
      file: arguments.file.filter(|file| file.as_os_str() != "-"),
      saves: arguments.saves,
      is_development: arguments.development.is_development(),
    }
  }

  /// Reads the recording that `replay` or `verify` names. Its ticks step back to back when `is_fast_forward`.
  ///
  /// # Errors
  ///
  /// Returns the reason for refusing `--record` into the replayed file, `--save-every 0`, or both options together.
  fn read_recording(recording: &GameRecordingArguments, is_fast_forward: bool) -> Result<GameReplayPlan, String> {
    if recording.record.as_deref() == Some(recording.file.as_path()) {
      return Err(String::from(
        "'replay' and 'record' name the same file: a replay is recorded again into a new file",
      ));
    }

    let mode: GameReplayMode = match (&recording.record, recording.save_every.map(NonZeroU64::new)) {
      (_, Some(None)) => return Err(String::from("'save_every' counts ticks from 1")),
      (Some(_), Some(Some(_))) => {
        return Err(String::from(
          "'save_every' cannot go with 'record': a replay recorded again takes any digest, so its saves would prove \
           nothing",
        ));
      }
      (Some(file), None) => GameReplayMode::RecordAgain(file.clone()),
      (None, Some(Some(every))) => GameReplayMode::SaveEvery(every),
      (None, None) => GameReplayMode::Compare,
    };

    Ok(GameReplayPlan {
      file: recording.file.clone(),
      mode,
      is_fast_forward,
    })
  }
}
