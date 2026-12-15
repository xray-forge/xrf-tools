use std::sync::Arc;

use xrf_game_command::{CommandDeclaration, CommandExposure, CommandKind, CommandNoArguments, CommandValues};
use xrf_game_contract::Difficulty;
use xrf_game_navigation::PatrolRouteType;
use xrf_logging::{LogFilter, LogLevels};

use crate::console::commands::alife::game_alife_command::GameAlifeCommand;
use crate::console::commands::alife::game_alife_events_command::{GameAlifeEventsArguments, GameAlifeEventsCommand};
use crate::console::commands::alife::game_alife_status_command::GameAlifeStatusCommand;
use crate::console::commands::alife::game_find_command::{GameFindArguments, GameFindCommand};
use crate::console::commands::alife::game_spawn_command::{GameSpawnArguments, GameSpawnCommand};
use crate::console::commands::camera::game_camera_free_command::{GameCameraFreeArguments, GameCameraFreeCommand};
use crate::console::commands::camera::game_camera_goto_command::{GameCameraGotoArguments, GameCameraGotoCommand};
use crate::console::commands::camera::game_camera_pose_command::{GameCameraPoseArguments, GameCameraPoseCommand};
use crate::console::commands::input::game_window_input_command::{GameWindowInputArguments, GameWindowInputCommand};
use crate::console::commands::inventory::game_inventory_command::{GameInventoryArguments, GameInventoryCommand};
use crate::console::commands::inventory::game_inventory_drop_command::{
  GameInventoryDropArguments, GameInventoryDropCommand,
};
use crate::console::commands::inventory::game_inventory_give_command::{
  GameInventoryGiveArguments, GameInventoryGiveCommand,
};
use crate::console::commands::inventory::game_inventory_move_command::{
  GameInventoryMoveArguments, GameInventoryMoveCommand,
};
use crate::console::commands::inventory::game_inventory_put_command::{
  GameInventoryPutArguments, GameInventoryPutCommand,
};
use crate::console::commands::inventory::game_inventory_quick_slot_command::{
  GameInventoryQuickSlotArguments, GameInventoryQuickSlotCommand,
};
use crate::console::commands::inventory::game_inventory_quick_use_command::{
  GameInventoryQuickUseArguments, GameInventoryQuickUseCommand,
};
use crate::console::commands::inventory::game_inventory_take_command::{
  GameInventoryTakeArguments, GameInventoryTakeCommand,
};
use crate::console::commands::inventory::game_inventory_use_command::{
  GameInventoryUseArguments, GameInventoryUseCommand,
};
use crate::console::commands::inventory::game_inventory_wield_command::{
  GameInventoryWieldArguments, GameInventoryWieldCommand,
};
use crate::console::commands::log::game_log_level::GameLogLevel;
use crate::console::commands::log::game_log_level_command::{GameLogLevelArguments, GameLogLevelCommand};
use crate::console::commands::movement::game_noclip_command::GameNoclipCommand;
use crate::console::commands::music::game_music_command::GameMusicCommand;
use crate::console::commands::music::game_music_list_command::GameMusicListCommand;
use crate::console::commands::music::game_music_set_command::{GameMusicSetArguments, GameMusicSetCommand};
use crate::console::commands::pace::game_pause_command::{GamePauseArguments, GamePauseCommand};
use crate::console::commands::pace::game_step_command::{GameStepArguments, GameStepCommand};
use crate::console::commands::patrol::game_patrol_list_command::{GamePatrolListArguments, GamePatrolListCommand};
use crate::console::commands::patrol::game_patrol_walk_command::{GamePatrolWalkArguments, GamePatrolWalkCommand};
use crate::console::commands::play::game_hooks_command::GameHooksCommand;
use crate::console::commands::play::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::console::commands::play::game_quit_command::GameQuitCommand;
use crate::console::commands::play::game_start_command::{GameStartArguments, GameStartCommand};
use crate::console::commands::play::game_status_command::GameStatusCommand;
use crate::console::commands::play::game_stop_command::GameStopCommand;
use crate::console::commands::play::game_travel_command::{GameTravelArguments, GameTravelCommand};
use crate::console::commands::rules::game_rules_difficulty_command::{
  GameRulesDifficultyArguments, GameRulesDifficultyCommand,
};
use crate::console::commands::save::game_load_command::{GameLoadArguments, GameLoadCommand};
use crate::console::commands::save::game_save_command::{GameSaveArguments, GameSaveCommand};
use crate::console::commands::save::game_saves_command::GameSavesCommand;
use crate::console::commands::save::game_saves_delete_command::{GameSavesDeleteArguments, GameSavesDeleteCommand};
use crate::console::commands::screenshot::game_screenshot_command::{GameScreenshotArguments, GameScreenshotCommand};
use crate::console::commands::settings::game_bind_command::{GameBindArguments, GameBindCommand};
use crate::console::commands::settings::game_settings_list_command::{
  GameSettingsListArguments, GameSettingsListCommand,
};
use crate::console::commands::settings::game_settings_save_command::GameSettingsSaveCommand;
use crate::console::commands::state::game_state_check_command::GameStateCheckCommand;
use crate::console::commands::time::game_time_factor_command::{GameTimeFactorArguments, GameTimeFactorCommand};
use crate::console::commands::time::game_time_of_day_command::{GameTimeOfDayArguments, GameTimeOfDayCommand};
use crate::console::commands::weapon::game_attack_command::{GameAttackArguments, GameAttackCommand};
use crate::console::commands::weapon::game_weapon_aim_command::GameWeaponAimCommand;
use crate::console::commands::weapon::game_weapon_ammo_command::GameWeaponAmmoCommand;
use crate::console::commands::weapon::game_weapon_command::GameWeaponCommand;
use crate::console::commands::weapon::game_weapon_fire_command::GameWeaponFireCommand;
use crate::console::commands::weapon::game_weapon_lower_command::GameWeaponLowerCommand;
use crate::console::commands::weapon::game_weapon_mode_next_command::GameWeaponModeNextCommand;
use crate::console::commands::weapon::game_weapon_mode_prev_command::GameWeaponModePrevCommand;
use crate::console::commands::weapon::game_weapon_release_command::GameWeaponReleaseCommand;
use crate::console::commands::weapon::game_weapon_reload_command::GameWeaponReloadCommand;
use crate::console::commands::weather::game_weather_command::GameWeatherCommand;
use crate::console::commands::weather::game_weather_fx_command::{GameWeatherFxArguments, GameWeatherFxCommand};
use crate::console::commands::weather::game_weather_list_command::{GameWeatherListArguments, GameWeatherListCommand};
use crate::console::commands::weather::game_weather_set_command::{GameWeatherSetArguments, GameWeatherSetCommand};
use crate::console::context::game_console_pace::GameConsolePace;
use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_console::read_back;
use crate::read::events::game_alife_events_reading::GameAlifeEventsReading;
use crate::read::find::game_find_read::GameFindRead;
use crate::read::patrol::game_patrol_list_read::GamePatrolListRead;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;

#[test]
fn reads_every_declared_commands_built_line_back_to_its_arguments() {
  for switch in [Some(true), Some(false), None] {
    read_back::<GamePauseCommand>(&GamePauseArguments { switch });
  }

  for ticks in [Some(1), Some(100), Some(GameConsolePace::MOST_TICKS), None] {
    read_back::<GameStepCommand>(&GameStepArguments { ticks });
  }

  for factor in [
    Some(0.1),
    Some(6.0),
    Some(1_000.0),
    Some(f32::MIN_POSITIVE),
    Some(f32::MAX),
    None,
  ] {
    read_back::<GameTimeFactorCommand>(&GameTimeFactorArguments { factor });
  }

  for time in [Some("22:00"), Some("9:05"), None] {
    read_back::<GameTimeOfDayCommand>(&GameTimeOfDayArguments {
      time: time.map(String::from),
    });
  }

  for switch in [Some(true), Some(false), None] {
    read_back::<GameMenuCommand>(&GameMenuArguments { switch });
    read_back::<GameCameraFreeCommand>(&GameCameraFreeArguments { switch });
    read_back::<GameWindowInputCommand>(&GameWindowInputArguments { switch });
  }

  for kind in GameScreenshotKind::ALL.map(Some).into_iter().chain([None]) {
    read_back::<GameScreenshotCommand>(&GameScreenshotArguments { kind });
  }

  for id in [0, 12, CommandKind::MOST_WHOLE.unsigned_abs()] {
    read_back::<GameCameraGotoCommand>(&GameCameraGotoArguments { id });
  }

  let far: f32 = GameCameraPoseCommand::MOST_COORDINATE;

  for (position, target) in [([1.0, 2.5, -3.0], None), ([-far, 0.0, far], Some([4.0, 5.0, 6.0]))] {
    for (free, fade) in [(false, false), (true, false), (false, true), (true, true)] {
      read_back::<GameCameraPoseCommand>(&GameCameraPoseArguments {
        position,
        target,
        free,
        fade,
      });
    }
  }

  for (target, level) in [
    (Some("xrf_world"), Some(GameLogLevel::Trace)),
    (Some("xrf_world::alife"), Some(GameLogLevel::Default)),
    (Some("xrf_world"), None),
    (None, None),
  ] {
    read_back::<GameLogLevelCommand>(&GameLogLevelArguments {
      target: target.map(String::from),
      level,
    });
  }

  // A lone level reads into the target first, then settles as every target's level.
  let every: GameLogLevelArguments = GameLogLevelArguments {
    target: None,
    level: Some(GameLogLevel::Off),
  };
  let line: String = GameLogLevelCommand::create_line(&every).expect("a log line in its bounds");
  let values: CommandValues =
    CommandValues::read_words(&GameLogLevelCommand::signature(), "off").expect("a lone level read");

  assert_eq!(line, "log level off");
  assert_eq!(
    GameLogLevelCommand::read_arguments(&values).map(GameLogLevelCommand::settle),
    Ok(every)
  );

  for count in [Some(1), Some(GameFindRead::MOST_ROWS), None] {
    read_back::<GameFindCommand>(&GameFindArguments {
      text: String::from("medusa"),
      count,
    });
  }

  for seed in [Some(0), Some(7), Some(CommandKind::MOST_WHOLE.unsigned_abs()), None] {
    for difficulty in Difficulty::ALL.map(Some).into_iter().chain([None]) {
      read_back::<GameStartCommand>(&GameStartArguments {
        spawn: String::from(GameStartCommand::MENU_SPAWN),
        seed,
        difficulty,
      });
    }
  }

  for difficulty in Difficulty::ALL.map(Some).into_iter().chain([None]) {
    read_back::<GameRulesDifficultyCommand>(&GameRulesDifficultyArguments { difficulty });
  }

  for name in [Some("first light"), Some("quicksave_1"), None] {
    read_back::<GameSaveCommand>(&GameSaveArguments {
      name: name.map(String::from),
    });
    read_back::<GameLoadCommand>(&GameLoadArguments {
      name: name.map(String::from),
    });
  }

  read_back::<GameSavesDeleteCommand>(&GameSavesDeleteArguments {
    name: String::from("first light"),
  });

  for part in [Some("view.shadows."), None] {
    read_back::<GameSettingsListCommand>(&GameSettingsListArguments {
      part: part.map(String::from),
    });
  }

  for (key, second) in [
    (Some("kW"), true),
    (Some("none"), true),
    (Some("Up"), false),
    (None, false),
  ] {
    read_back::<GameBindCommand>(&GameBindArguments {
      action: String::from("forward"),
      key: key.map(String::from),
      second,
    });
  }

  for count in [Some(0), Some(50), Some(GameAlifeEventsReading::MOST_ROWS), None] {
    read_back::<GameAlifeEventsCommand>(&GameAlifeEventsArguments { count });
  }

  for all in [true, false] {
    read_back::<GameWeatherListCommand>(&GameWeatherListArguments { all });
    read_back::<GameWeatherSetCommand>(&GameWeatherSetArguments {
      cycle: String::from("w_rain1"),
      cut: all,
    });
  }

  for effect in [Some("fx_rain"), None] {
    read_back::<GameWeatherFxCommand>(&GameWeatherFxArguments {
      effect: effect.map(String::from),
    });
  }

  for track in ["music\\zaton_2", "auto"] {
    read_back::<GameMusicSetCommand>(&GameMusicSetArguments {
      track: String::from(track),
    });
  }

  for count in [Some(1), Some(GamePatrolListRead::MAX_ROWS), None] {
    read_back::<GamePatrolListCommand>(&GamePatrolListArguments { count });
  }

  for (patrol, route) in [
    (Some("walk"), Some(PatrolRouteType::Stop)),
    (Some("walk"), Some(PatrolRouteType::Continue)),
    (Some("walk"), None),
    (None, None),
  ] {
    read_back::<GamePatrolWalkCommand>(&GamePatrolWalkArguments {
      id: 12,
      patrol: patrol.map(String::from),
      route,
    });
  }

  for owner in [Some(40), Some(CommandKind::MOST_WHOLE.unsigned_abs()), None] {
    read_back::<GameInventoryCommand>(&GameInventoryArguments { owner });
    read_back::<GameInventoryGiveCommand>(&GameInventoryGiveArguments {
      section: String::from("wpn_ak74"),
      owner,
    });
    read_back::<GameInventoryTakeCommand>(&GameInventoryTakeArguments { item: 12, owner });
    read_back::<GameInventoryPutCommand>(&GameInventoryPutArguments {
      holder: 30,
      item: 12,
      owner,
    });
    read_back::<GameInventoryDropCommand>(&GameInventoryDropArguments { item: 12, owner });
    read_back::<GameInventoryUseCommand>(&GameInventoryUseArguments { item: 12, owner });

    for place in ["3", "belt", "ruck"] {
      read_back::<GameInventoryMoveCommand>(&GameInventoryMoveArguments {
        item: 12,
        place: String::from(place),
        owner,
      });
    }

    for slot in [0, 3, u8::MAX] {
      read_back::<GameInventoryWieldCommand>(&GameInventoryWieldArguments { slot, owner });
    }

    for slot in [1, 4] {
      read_back::<GameInventoryQuickUseCommand>(&GameInventoryQuickUseArguments { slot, owner });

      for section in ["bread", "none"] {
        read_back::<GameInventoryQuickSlotCommand>(&GameInventoryQuickSlotArguments {
          slot,
          section: String::from(section),
          owner,
        });
      }
    }
  }

  for target in [Some("7"), Some("off"), None] {
    read_back::<GameAttackCommand>(&GameAttackArguments {
      creature: 12,
      target: target.map(String::from),
    });
  }

  read_back::<GameSpawnCommand>(&GameSpawnArguments {
    section: String::from("bloodsucker_normal"),
  });
  read_back::<GameTravelCommand>(&GameTravelArguments {
    level: String::from("jupiter"),
  });
  read_back::<GameWeaponCommand>(&CommandNoArguments {});
  read_back::<GameWeaponFireCommand>(&CommandNoArguments {});
  read_back::<GameWeaponReleaseCommand>(&CommandNoArguments {});
  read_back::<GameWeaponAimCommand>(&CommandNoArguments {});
  read_back::<GameWeaponLowerCommand>(&CommandNoArguments {});
  read_back::<GameWeaponReloadCommand>(&CommandNoArguments {});
  read_back::<GameWeaponAmmoCommand>(&CommandNoArguments {});
  read_back::<GameWeaponModeNextCommand>(&CommandNoArguments {});
  read_back::<GameWeaponModePrevCommand>(&CommandNoArguments {});
  read_back::<GameAlifeCommand>(&CommandNoArguments {});
  read_back::<GameAlifeStatusCommand>(&CommandNoArguments {});
  read_back::<GameMusicCommand>(&CommandNoArguments {});
  read_back::<GameMusicListCommand>(&CommandNoArguments {});
  read_back::<GameWeatherCommand>(&CommandNoArguments {});
  read_back::<GameQuitCommand>(&CommandNoArguments {});
  read_back::<GameStopCommand>(&CommandNoArguments {});
  read_back::<GameSavesCommand>(&CommandNoArguments {});
  read_back::<GameSettingsSaveCommand>(&CommandNoArguments {});
  read_back::<GameNoclipCommand>(&CommandNoArguments {});
  read_back::<GameStatusCommand>(&CommandNoArguments {});
  read_back::<GameStateCheckCommand>(&CommandNoArguments {});
  read_back::<GameHooksCommand>(&CommandNoArguments {});
}

/// `camera pose` is the camera group's, so a console assembled without the tools exposes it too.
#[test]
fn exposes_the_camera_pose_from_the_camera_group() {
  let console: GameConsole = GameConsole::new(Arc::new(LogLevels::new(LogFilter::without_directives())));
  let exposed: Vec<String> = console
    .list_commands()
    .filter_map(|command| {
      command
        .exposure
        .map(|exposure| format!("{} as {}", command.name, exposure.call))
    })
    .collect();

  assert_eq!(exposed, ["camera pose as pose"]);
  assert_eq!(GameCameraPoseCommand::EXPOSURE, Some(CommandExposure { call: "pose" }));
}
