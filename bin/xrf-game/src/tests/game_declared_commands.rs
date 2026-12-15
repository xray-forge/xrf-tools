use std::fmt::Debug;
use std::sync::Arc;

use xrf_game_command::{
  CommandAvailability, CommandDeclaration, CommandExposure, CommandKind, CommandNoArguments, CommandValues,
};
use xrf_game_contract::Difficulty;
use xrf_game_devtools::DevtoolsPanelKind;
use xrf_game_navigation::PatrolRouteType;
use xrf_game_ui::UiSavesAction;
use xrf_game_wire::GameReadSubject;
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
use crate::input::game_binding_press::GameBindingPress;
use crate::overlay::game_overlay::GameOverlay;
use crate::read::patrol::game_patrol_list_read::GamePatrolListRead;
use crate::screen::game_saves_window::GameSavesWindow;
use crate::tests::fixtures::{console, list_menu_lines};
use crate::tools::devtools::commands::game_inspect_command::{GameInspectArguments, GameInspectCommand};
use crate::tools::devtools::commands::game_panel_command::{GamePanelArguments, GamePanelCommand};
use crate::tools::devtools::commands::game_tools_command::{GameToolsArguments, GameToolsCommand};
use crate::tools::draw::commands::game_draw_command::{GameDrawArguments, GameDrawCommand};
use crate::tools::draw::commands::game_view_debug_command::{GameViewDebugArguments, GameViewDebugCommand};
use crate::tools::draw::game_debug_view::GameDebugView;
use crate::tools::draw::game_draw_kind::GameDrawKind;
use crate::tools::screenshot::game_screenshot_command::{GameScreenshotArguments, GameScreenshotCommand};
use crate::tools::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::tools::timing::commands::game_timings_frame_command::{GameTimingsFrameArguments, GameTimingsFrameCommand};
use crate::tools::timing::commands::game_timings_main_command::GameTimingsMainCommand;
use crate::tools::timing::commands::game_timings_tick_command::GameTimingsTickCommand;

/// Every registered command, each declared, by its whole name with the availability it states, the console's and the
/// tools' alike.
const DECLARED: [(&str, CommandAvailability); 70] = [
  ("alife", CommandAvailability::Development),
  ("alife events", CommandAvailability::Development),
  ("alife status", CommandAvailability::Development),
  ("attack", CommandAvailability::Development),
  ("bind", CommandAvailability::Release),
  ("camera free", CommandAvailability::Development),
  ("camera goto", CommandAvailability::Development),
  ("camera pose", CommandAvailability::Development),
  ("draw", CommandAvailability::Development),
  ("find", CommandAvailability::Development),
  ("hooks", CommandAvailability::Development),
  ("inspect", CommandAvailability::Development),
  ("inventory", CommandAvailability::Development),
  ("inventory drop", CommandAvailability::Development),
  ("inventory give", CommandAvailability::Development),
  ("inventory move", CommandAvailability::Development),
  ("inventory put", CommandAvailability::Development),
  ("inventory quick_slot", CommandAvailability::Development),
  ("inventory quick_use", CommandAvailability::Development),
  ("inventory take", CommandAvailability::Development),
  ("inventory use", CommandAvailability::Development),
  ("inventory wield", CommandAvailability::Development),
  ("load", CommandAvailability::Release),
  ("log level", CommandAvailability::Development),
  ("menu", CommandAvailability::Release),
  ("music", CommandAvailability::Development),
  ("music list", CommandAvailability::Development),
  ("music set", CommandAvailability::Development),
  ("noclip", CommandAvailability::Development),
  ("panel", CommandAvailability::Development),
  ("patrol list", CommandAvailability::Development),
  ("patrol walk", CommandAvailability::Development),
  ("pause", CommandAvailability::Release),
  ("quit", CommandAvailability::Release),
  ("rules", CommandAvailability::Release),
  ("rules difficulty", CommandAvailability::Release),
  ("save", CommandAvailability::Release),
  ("saves", CommandAvailability::Release),
  ("saves delete", CommandAvailability::Release),
  ("screenshot", CommandAvailability::Release),
  ("settings list", CommandAvailability::Release),
  ("settings save", CommandAvailability::Release),
  ("spawn", CommandAvailability::Development),
  ("start", CommandAvailability::Release),
  ("state_check", CommandAvailability::Development),
  ("status", CommandAvailability::Development),
  ("step", CommandAvailability::Development),
  ("stop", CommandAvailability::Release),
  ("time", CommandAvailability::Development),
  ("time factor", CommandAvailability::Development),
  ("timings frame", CommandAvailability::Development),
  ("timings main", CommandAvailability::Development),
  ("timings tick", CommandAvailability::Development),
  ("tools", CommandAvailability::Development),
  ("travel", CommandAvailability::Development),
  ("view debug", CommandAvailability::Development),
  ("weapon", CommandAvailability::Development),
  ("weapon aim", CommandAvailability::Development),
  ("weapon ammo", CommandAvailability::Development),
  ("weapon fire", CommandAvailability::Development),
  ("weapon lower", CommandAvailability::Development),
  ("weapon mode_next", CommandAvailability::Development),
  ("weapon mode_prev", CommandAvailability::Development),
  ("weapon release", CommandAvailability::Development),
  ("weapon reload", CommandAvailability::Development),
  ("weather", CommandAvailability::Development),
  ("weather fx", CommandAvailability::Development),
  ("weather list", CommandAvailability::Development),
  ("weather set", CommandAvailability::Development),
  ("window_input", CommandAvailability::Release),
];

/// Builds `C`'s line with `arguments` as the tools do, then reads the words after its name back against its signature
/// into its arguments, which are `arguments` again.
fn read_back<C: CommandDeclaration>(arguments: &C::Arguments)
where
  C::Arguments: Debug + PartialEq,
{
  let line: String = C::create_line(arguments).expect("a line in its bounds");
  let name: String = C::signature().format_name();
  let words: &str = line
    .strip_prefix(name.as_str())
    .unwrap_or_else(|| panic!("'{line}' starts with {name}"));
  let values: CommandValues = CommandValues::read_words(&C::signature(), words)
    .unwrap_or_else(|refusal| panic!("'{line}' is refused: {refusal}"));

  assert_eq!(&C::read_arguments(&values).expect("its arguments"), arguments, "{line}");
}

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
    read_back::<GameToolsCommand>(&GameToolsArguments { switch });

    for name in DevtoolsPanelKind::ALL.map(Some).into_iter().chain([None]) {
      read_back::<GamePanelCommand>(&GamePanelArguments { name, switch });
    }

    for kind in GameDrawKind::ALL.map(Some).into_iter().chain([None]) {
      read_back::<GameDrawCommand>(&GameDrawArguments { kind, switch });
    }
  }

  for view in GameDebugView::ALL.map(Some).into_iter().chain([None]) {
    read_back::<GameViewDebugCommand>(&GameViewDebugArguments { view });
  }

  for kind in GameScreenshotKind::ALL.map(Some).into_iter().chain([None]) {
    read_back::<GameScreenshotCommand>(&GameScreenshotArguments { kind });
  }

  for id in [0, 12, CommandKind::MOST_WHOLE.unsigned_abs()] {
    read_back::<GameCameraGotoCommand>(&GameCameraGotoArguments { id });
    read_back::<GameInspectCommand>(&GameInspectArguments { id });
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

  for count in [Some(1), Some(GameReadSubject::MOST_ROWS), None] {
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

  for count in [Some(0), Some(50), Some(GameReadSubject::MOST_ROWS), None] {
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

  for seconds in [Some(0.5), Some(10.0), None] {
    read_back::<GameTimingsFrameCommand>(&GameTimingsFrameArguments { seconds });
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
  read_back::<GameTimingsTickCommand>(&CommandNoArguments {});
  read_back::<GameTimingsMainCommand>(&CommandNoArguments {});
  read_back::<GameQuitCommand>(&CommandNoArguments {});
  read_back::<GameStopCommand>(&CommandNoArguments {});
  read_back::<GameSavesCommand>(&CommandNoArguments {});
  read_back::<GameSettingsSaveCommand>(&CommandNoArguments {});
  read_back::<GameNoclipCommand>(&CommandNoArguments {});
  read_back::<GameStatusCommand>(&CommandNoArguments {});
  read_back::<GameStateCheckCommand>(&CommandNoArguments {});
  read_back::<GameHooksCommand>(&CommandNoArguments {});
}

#[test]
fn declares_every_registered_command_with_the_availability_it_states() {
  let console: GameConsole = console();
  let registered: Vec<(&str, CommandAvailability)> = console
    .list_commands()
    .map(|command| (command.name.as_str(), command.availability))
    .collect();

  assert_eq!(registered, DECLARED);
  assert_eq!(
    console.find_availability("help"),
    Some(CommandAvailability::Release),
    "the console's own help is declared too"
  );
}

/// A command is exposed by its declaration alone, registered by its own system with the call it names: no list kept
/// elsewhere, so the bridge lists a tool for each from the description. `camera pose` is the camera group's, so a
/// console assembled without the tools holds it too.
#[test]
fn registers_each_exposed_command_with_the_call_its_declaration_names_by_its_own_system() {
  let exposed = |console: &GameConsole| {
    console
      .list_commands()
      .filter_map(|command| {
        command
          .exposure
          .map(|exposure| format!("{} as {}", command.name, exposure.call))
      })
      .collect::<Vec<String>>()
  };

  assert_eq!(exposed(&console()), ["camera pose as pose"]);
  assert_eq!(
    exposed(&GameConsole::new(Arc::new(LogLevels::new(
      LogFilter::without_directives()
    )))),
    ["camera pose as pose"],
    "the camera group registers it, not the tools"
  );
  assert_eq!(GameCameraPoseCommand::EXPOSURE, Some(CommandExposure { call: "pose" }));
}

/// A line the game's own menu, its saves window and the player's keys send names a command every run holds, as X-Ray's
/// menu starts and loads through console lines; the screenshot key's lines are among them, and so are the Pause key's
/// `pause` and the takeover chord's `window_input on`, the person at the machine's way back to the keyboard and mouse.
/// The slot, quick use and weapon keys send no line: their acts go to the loop as the player's controls, so a
/// `Development` declaration of the same act gates nothing they do. Lines the developer layer sends (the tools' menu
/// bar and panels) may name any. So may Escape's `camera free off`: the player sends it only while a free camera flies,
/// and only the camera group's `Development` verbs start one, the View menu running `camera free on` and the bridge's
/// free pose standing on the same flight. So may the noclip key's `noclip`, a cheat by nature, which sends its line
/// so the development gate refuses it in a release run as it refuses the line typed.
#[test]
fn names_a_release_command_in_every_line_the_menu_and_the_players_keys_send() {
  let console: GameConsole = console();
  let mut window: GameSavesWindow = GameSavesWindow::default();
  let mut lines: Vec<String> = list_menu_lines();

  for action in [
    UiSavesAction::Load(String::from("first light")),
    UiSavesAction::Delete(String::from("first light")),
    UiSavesAction::Save(String::from("first light")),
  ] {
    window.lend().ask(action);
  }

  lines.extend(window.take_asked(true).0);
  lines.extend(
    [GameBindingPress::QuickSave, GameBindingPress::QuickLoad]
      .into_iter()
      .filter_map(GameOverlay::create_quick_line),
  );
  // Escape opens the menu over a game played and closes it again.
  lines.extend([true, false].map(|is_open| {
    GameMenuCommand::create_line(&GameMenuArguments { switch: Some(is_open) }).expect("a menu line in its bounds")
  }));
  lines.extend(
    GameScreenshotKind::ALL
      .map(|kind| GameScreenshotCommand::create_kind_line(kind).expect("a screenshot line in its bounds")),
  );
  lines.extend([
    GamePauseCommand::create_release_line(&GamePauseArguments { switch: None }).expect("a pause line in its bounds"),
    GameWindowInputCommand::create_release_line(&GameWindowInputArguments { switch: Some(true) })
      .expect("a window input line in its bounds"),
  ]);

  assert_eq!(lines.len(), 8 * Difficulty::ALL.len() + 4 + 2 + 2 + 2 + 2, "{lines:?}");

  for line in lines {
    assert_eq!(
      console.find_availability(&line),
      Some(CommandAvailability::Release),
      "'{line}' names no release command"
    );
  }

  for line in [
    GameCameraFreeCommand::create_line(&GameCameraFreeArguments { switch: Some(true) }),
    GameCameraFreeCommand::create_line(&GameCameraFreeArguments { switch: Some(false) }),
    GameCameraGotoCommand::create_line(&GameCameraGotoArguments { id: 12 }),
    GameCameraPoseCommand::create_line(&GameCameraPoseArguments {
      position: [1.0, 2.0, 3.0],
      target: None,
      free: true,
      fade: false,
    }),
  ] {
    let line: String = line.expect("a camera line in its bounds");

    assert_eq!(
      console.find_availability(&line),
      Some(CommandAvailability::Development),
      "'{line}' starts or ends a flight only in a development run"
    );
  }
}
