use std::num::NonZeroU64;

use xrf_game_movement::MovementMode;
use xrf_game_server::{GameFileSystem, GameStartArguments as GameStartWords, GameStartCommand};
use xrf_game_state::GameRules;

use crate::arguments::game_arguments::GameArguments;
use crate::arguments::game_verb_argument::GameVerbArgument;
use crate::arguments::verb::game_console_arguments::GameConsoleArguments;
use crate::arguments::verb::game_export_definition_docs_arguments::GameExportDefinitionDocsArguments;
use crate::arguments::verb::game_export_shaders_arguments::GameExportShadersArguments;
use crate::arguments::verb::game_load_arguments::GameLoadArguments;
use crate::arguments::verb::game_recording_arguments::GameRecordingArguments;
use crate::arguments::verb::game_replay_arguments::GameReplayArguments;
use crate::arguments::verb::game_start_arguments::GameStartArguments;
use crate::arguments::verb::game_validate_configs_arguments::GameValidateConfigsArguments;
use crate::arguments::verb::game_verify_arguments::GameVerifyArguments;
use crate::launch::game_development_option::GameDevelopmentOption;
use crate::launch::game_launch_plan::GameLaunchPlan;
use crate::launch::game_launch_run::GameLaunchRun;
use crate::launch::game_replay_mode::GameReplayMode;
use crate::launch::game_replay_plan::GameReplayPlan;
use crate::launch::game_window_options::GameWindowOptions;

impl GameLaunchPlan {
  /// Reads parsed `arguments` into the plan: each verb into its run, the bare command line into the menu's. A verb
  /// takes only the options its run serves, so most contradictions never parse; this refuses the rest, naming options
  /// as a bridge's `game_start` names them. `start`'s values are read as the console's `start` reads its words, so
  /// both take the same words and a difficulty alone passes over the seed.
  ///
  /// # Errors
  ///
  /// Refuses, saying why: a development option (`GameDevelopmentOption`) in a run that is not a development one; a
  /// replay recorded again into its own file, saves loaded back every no tick or beside a replay recorded again, whose
  /// partings are expected; `start`'s words as the console refuses them (a seed that is no whole number in its
  /// bounds); or a spawn that names none of the spawns directory.
  pub fn read(arguments: GameArguments) -> Result<Self, String> {
    let GameArguments {
      tree,
      mode,
      window,
      verb,
    } = arguments;

    let Some(verb) = verb else {
      let window: GameWindowOptions = window.into();

      GameDevelopmentOption::Mode.check(mode.is_some(), &window)?;

      return Ok(Self {
        root: tree.root,
        is_caching: !tree.no_cache,
        run: GameLaunchRun::Menu {
          mode: MovementMode::from(mode.unwrap_or_default()),
          window,
        },
      });
    };

    match verb {
      GameVerbArgument::Start(GameStartArguments {
        spawn,
        seed,
        difficulty,
        tree,
        record,
        paused,
        mode,
        window,
      }) => {
        let window: GameWindowOptions = window.into();

        GameDevelopmentOption::Paused.check(paused, &window)?;
        GameDevelopmentOption::Mode.check(mode.is_some(), &window)?;

        let words: Vec<&str> = [Some(spawn.as_str()), seed.as_deref(), difficulty.as_deref()]
          .into_iter()
          .flatten()
          .collect();
        let start: GameStartWords = GameStartCommand::read_words(&words).map_err(|refusal| refusal.to_string())?;
        let rules: GameRules = start.get_rules();
        let GameStartWords { spawn, seed, .. } = start;

        if let Some(reason) = GameFileSystem::check_spawn_name(&spawn) {
          return Err(reason);
        }

        Ok(Self {
          root: tree.root,
          is_caching: !tree.no_cache,
          run: GameLaunchRun::Start {
            spawn,
            seed,
            rules,
            record,
            is_paused: paused,
            mode: MovementMode::from(mode.unwrap_or_default()),
            window,
          },
        })
      }
      GameVerbArgument::Load(GameLoadArguments {
        file,
        tree,
        record,
        paused,
        mode,
        window,
      }) => {
        let window: GameWindowOptions = window.into();

        GameDevelopmentOption::Paused.check(paused, &window)?;
        GameDevelopmentOption::Mode.check(mode.is_some(), &window)?;

        Ok(Self {
          root: tree.root,
          is_caching: !tree.no_cache,
          run: GameLaunchRun::Load {
            file,
            record,
            is_paused: paused,
            mode: MovementMode::from(mode.unwrap_or_default()),
            window,
          },
        })
      }
      GameVerbArgument::Replay(GameReplayArguments {
        recording,
        fast_forward,
        exit_at_end,
        paused,
        window,
      }) => {
        let window: GameWindowOptions = window.into();

        GameDevelopmentOption::Paused.check(paused, &window)?;

        let replay: GameReplayPlan = Self::read_replay(&recording, fast_forward)?;

        Ok(Self {
          root: recording.tree.root,
          is_caching: !recording.tree.no_cache,
          run: GameLaunchRun::Replay {
            replay,
            is_exit_at_end: exit_at_end,
            is_paused: paused,
            window,
          },
        })
      }
      GameVerbArgument::Verify(GameVerifyArguments { recording }) => {
        let replay: GameReplayPlan = Self::read_replay(&recording, true)?;

        Ok(Self {
          root: recording.tree.root,
          is_caching: !recording.tree.no_cache,
          run: GameLaunchRun::Verify(replay),
        })
      }
      GameVerbArgument::Console(GameConsoleArguments {
        file,
        tree,
        saves,
        development,
      }) => Ok(Self {
        root: tree.root,
        is_caching: !tree.no_cache,
        run: GameLaunchRun::Console {
          // `-` names standard input, as a Unix tool reads it.
          file: file.filter(|file| file.as_os_str() != "-"),
          saves,
          is_development: development.is_development(),
        },
      }),
      GameVerbArgument::ValidateConfigs(GameValidateConfigsArguments { json, tree }) => Ok(Self {
        root: tree.root,
        is_caching: !tree.no_cache,
        run: GameLaunchRun::ValidateConfigs { is_json: json },
      }),
      GameVerbArgument::ExportShaders(GameExportShadersArguments { directory, tree }) => Ok(Self {
        root: tree.root,
        is_caching: !tree.no_cache,
        run: GameLaunchRun::ExportShaders { directory },
      }),
      GameVerbArgument::ExportDefinitionDocs(GameExportDefinitionDocsArguments { directory }) => Ok(Self {
        root: None,
        is_caching: true,
        run: GameLaunchRun::ExportDefinitionDocs { directory },
      }),
      GameVerbArgument::Help { json } => Ok(Self {
        root: None,
        is_caching: true,
        run: GameLaunchRun::Help { is_json: json },
      }),
    }
  }

  /// Reads the replay `recording` names into its plan, its ticks stepped back to back when `is_fast_forward`.
  ///
  /// # Errors
  ///
  /// Refuses a replay recorded again into its own file, or saved and loaded back every no tick or beside a recording
  /// again.
  fn read_replay(recording: &GameRecordingArguments, is_fast_forward: bool) -> Result<GameReplayPlan, String> {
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
