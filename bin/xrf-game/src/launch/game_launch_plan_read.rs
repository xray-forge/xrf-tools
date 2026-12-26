use std::num::NonZeroU64;

use xrf_game_movement::MovementMode;
use xrf_game_server::{GameFileSystem, GameStartArguments as GameStartWords, GameStartCommand};
use xrf_game_state::GameRules;

use crate::arguments::game_arguments::GameArguments;
use crate::arguments::game_verb_argument::GameVerbArgument;
use crate::arguments::verb::game_console_arguments::GameConsoleArguments;
use crate::arguments::verb::game_load_arguments::GameLoadArguments;
use crate::arguments::verb::game_recording_arguments::GameRecordingArguments;
use crate::arguments::verb::game_replay_arguments::GameReplayArguments;
use crate::arguments::verb::game_start_arguments::GameStartArguments;
use crate::launch::game_console_plan::GameConsolePlan;
use crate::launch::game_launch_answer::GameLaunchAnswer;
use crate::launch::game_launch_plan::GameLaunchPlan;
use crate::launch::game_launch_run::GameLaunchRun;
use crate::launch::game_replay_mode::GameReplayMode;
use crate::launch::game_replay_plan::GameReplayPlan;
use crate::launch::windowed::game_development_option::GameDevelopmentOption;
use crate::launch::windowed::game_window_options::GameWindowOptions;
use crate::launch::windowed::game_windowed_plan::GameWindowedPlan;
use crate::launch::windowed::game_windowed_start::GameWindowedStart;

impl GameLaunchPlan {
  /// Reads parsed `arguments` into the plan: each verb into what it asks for, the bare command line into the menu's
  /// window. A verb takes only the options it serves, so most contradictions never parse; this refuses the rest, naming
  /// options as a bridge's `game_start` names them.
  ///
  /// # Errors
  ///
  /// Refuses, saying why: a development option (`GameDevelopmentOption`) in a run that is not a development one; a
  /// replay recorded again into its own file, saves loaded back every no tick or beside a replay recorded again, whose
  /// partings are expected; `start`'s words as the console refuses them (a seed that is no whole number in its
  /// bounds); or a spawn that names none of the spawns directory.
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
      Some(GameVerbArgument::ValidateConfigs(arguments)) => Self::Run(GameLaunchRun::ValidateConfigs {
        tree: arguments.tree.into(),
        is_json: arguments.json,
      }),
      Some(GameVerbArgument::ImportDefinitions(arguments)) => Self::Run(GameLaunchRun::ImportDefinitions {
        tree: arguments.tree.into(),
        directory: arguments.directory,
        is_forced: arguments.force,
      }),
      Some(GameVerbArgument::ExportShaders(arguments)) => Self::Answer(GameLaunchAnswer::ExportShaders {
        directory: arguments.directory,
        tree: arguments.tree.into(),
      }),
      Some(GameVerbArgument::ExportDefinitionDocs(arguments)) => Self::Answer(GameLaunchAnswer::ExportDefinitionDocs {
        directory: arguments.directory,
      }),
      Some(GameVerbArgument::Help { json }) => Self::Answer(GameLaunchAnswer::Help { is_json: json }),
    })
  }

  /// Reads the bare command line, a window on the menu.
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

  /// Reads `start`, whose values are read as the console's `start` reads its words, so both take the same words and a
  /// difficulty alone passes over the seed.
  fn read_start(arguments: GameStartArguments) -> Result<GameWindowedPlan, String> {
    let window: GameWindowOptions = arguments.window.into();

    GameDevelopmentOption::Paused.check(arguments.paused, &window)?;
    GameDevelopmentOption::Mode.check(arguments.mode.is_some(), &window)?;

    let words: Vec<&str> = [
      Some(arguments.spawn.as_str()),
      arguments.seed.as_deref(),
      arguments.difficulty.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect();
    let start: GameStartWords = GameStartCommand::read_words(&words).map_err(|refusal| refusal.to_string())?;
    let rules: GameRules = start.get_rules();

    if let Some(reason) = GameFileSystem::check_spawn_name(&start.spawn) {
      return Err(reason);
    }

    Ok(GameWindowedPlan {
      tree: arguments.tree.into(),
      start: GameWindowedStart::Start {
        spawn: start.spawn,
        seed: start.seed,
        rules,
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
      // `-` names standard input, as a Unix tool reads it.
      file: arguments.file.filter(|file| file.as_os_str() != "-"),
      saves: arguments.saves,
      is_development: arguments.development.is_development(),
    }
  }

  /// Reads the recording `replay` and `verify` name into its plan, its ticks stepped back to back when
  /// `is_fast_forward`.
  ///
  /// # Errors
  ///
  /// Refuses a replay recorded again into its own file, or saved and loaded back every no tick or beside a recording
  /// again.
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
