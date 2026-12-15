use std::fmt::Debug;

use xrf_game_navigation::PatrolRouteType;
use xrf_game_ui::{UiMainMenuAsk, UiSavesAction};
use xrf_game_wire::{
  CommandAvailability, CommandDeclaration, CommandKind, CommandNoArguments, CommandValues, GameReadSubject,
};

use crate::console::commands::alife::game_alife_command::GameAlifeCommand;
use crate::console::commands::alife::game_alife_events_command::{GameAlifeEventsArguments, GameAlifeEventsCommand};
use crate::console::commands::alife::game_alife_status_command::GameAlifeStatusCommand;
use crate::console::commands::alife::game_spawn_command::{GameSpawnArguments, GameSpawnCommand};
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
use crate::console::commands::music::game_music_command::GameMusicCommand;
use crate::console::commands::music::game_music_list_command::GameMusicListCommand;
use crate::console::commands::music::game_music_set_command::{GameMusicSetArguments, GameMusicSetCommand};
use crate::console::commands::pace::game_pause_command::{GamePauseArguments, GamePauseCommand};
use crate::console::commands::pace::game_step_command::{GameStepArguments, GameStepCommand};
use crate::console::commands::patrol::game_patrol_list_command::{GamePatrolListArguments, GamePatrolListCommand};
use crate::console::commands::patrol::game_patrol_walk_command::{GamePatrolWalkArguments, GamePatrolWalkCommand};
use crate::console::commands::play::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::console::commands::play::game_quit_command::GameQuitCommand;
use crate::console::commands::play::game_start_command::{GameStartArguments, GameStartCommand};
use crate::console::commands::play::game_stop_command::GameStopCommand;
use crate::console::commands::save::game_load_command::{GameLoadArguments, GameLoadCommand};
use crate::console::commands::save::game_save_command::{GameSaveArguments, GameSaveCommand};
use crate::console::commands::save::game_saves_command::GameSavesCommand;
use crate::console::commands::save::game_saves_delete_command::{GameSavesDeleteArguments, GameSavesDeleteCommand};
use crate::console::commands::settings::game_bind_command::{GameBindArguments, GameBindCommand};
use crate::console::commands::settings::game_settings_list_command::{
  GameSettingsListArguments, GameSettingsListCommand,
};
use crate::console::commands::settings::game_settings_save_command::GameSettingsSaveCommand;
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
use crate::screen::game_main_menu::GameMainMenu;
use crate::screen::game_saves_window::GameSavesWindow;
use crate::tests::fixtures::console;
use crate::tools::timing::commands::game_timings_frame_command::{GameTimingsFrameArguments, GameTimingsFrameCommand};
use crate::tools::timing::commands::game_timings_main_command::GameTimingsMainCommand;
use crate::tools::timing::commands::game_timings_tick_command::GameTimingsTickCommand;

/// Every declared command by its whole name with the availability it states, the console's and the tools' alike.
const DECLARED: [(&str, CommandAvailability); 51] = [
  ("alife", CommandAvailability::Development),
  ("alife events", CommandAvailability::Development),
  ("alife status", CommandAvailability::Development),
  ("attack", CommandAvailability::Cheat),
  ("bind", CommandAvailability::Shipping),
  ("inventory", CommandAvailability::Development),
  ("inventory drop", CommandAvailability::Cheat),
  ("inventory give", CommandAvailability::Cheat),
  ("inventory move", CommandAvailability::Cheat),
  ("inventory put", CommandAvailability::Cheat),
  ("inventory quick_slot", CommandAvailability::Cheat),
  ("inventory quick_use", CommandAvailability::Cheat),
  ("inventory take", CommandAvailability::Cheat),
  ("inventory use", CommandAvailability::Cheat),
  ("inventory wield", CommandAvailability::Cheat),
  ("load", CommandAvailability::Shipping),
  ("menu", CommandAvailability::Shipping),
  ("music", CommandAvailability::Development),
  ("music list", CommandAvailability::Development),
  ("music set", CommandAvailability::Cheat),
  ("patrol list", CommandAvailability::Cheat),
  ("patrol walk", CommandAvailability::Cheat),
  ("pause", CommandAvailability::Cheat),
  ("quit", CommandAvailability::Shipping),
  ("save", CommandAvailability::Shipping),
  ("saves", CommandAvailability::Shipping),
  ("saves delete", CommandAvailability::Shipping),
  ("settings list", CommandAvailability::Shipping),
  ("settings save", CommandAvailability::Shipping),
  ("spawn", CommandAvailability::Cheat),
  ("start", CommandAvailability::Shipping),
  ("step", CommandAvailability::Cheat),
  ("stop", CommandAvailability::Shipping),
  ("time", CommandAvailability::Cheat),
  ("time factor", CommandAvailability::Cheat),
  ("timings frame", CommandAvailability::Development),
  ("timings main", CommandAvailability::Development),
  ("timings tick", CommandAvailability::Development),
  ("weapon", CommandAvailability::Development),
  ("weapon aim", CommandAvailability::Cheat),
  ("weapon ammo", CommandAvailability::Cheat),
  ("weapon fire", CommandAvailability::Cheat),
  ("weapon lower", CommandAvailability::Cheat),
  ("weapon mode_next", CommandAvailability::Cheat),
  ("weapon mode_prev", CommandAvailability::Cheat),
  ("weapon release", CommandAvailability::Cheat),
  ("weapon reload", CommandAvailability::Cheat),
  ("weather", CommandAvailability::Development),
  ("weather fx", CommandAvailability::Cheat),
  ("weather list", CommandAvailability::Development),
  ("weather set", CommandAvailability::Cheat),
];

/// The commands still made from closures over their text, which state no availability: one leaves this list for
/// [`DECLARED`] as it is declared, and a new command is declared rather than added here.
const UNDECLARED: [&str; 17] = [
  "debug_view",
  "draw",
  "find",
  "free_camera",
  "goto",
  "hooks",
  "inspect",
  "jump_to_level",
  "log_level",
  "noclip",
  "panel",
  "pose",
  "screenshot",
  "state_check",
  "status",
  "tools",
  "window_input",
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
  }

  for seed in [Some(0), Some(7), Some(CommandKind::MOST_WHOLE.unsigned_abs()), None] {
    read_back::<GameStartCommand>(&GameStartArguments {
      spawn: String::from(GameStartCommand::MENU_SPAWN),
      seed,
    });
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
}

#[test]
fn states_every_declared_commands_availability_and_lists_every_command_left_undeclared() {
  let console: GameConsole = console();
  let declared: Vec<(&str, CommandAvailability)> = console
    .list_commands()
    .filter_map(|command| {
      command
        .availability
        .map(|availability| (command.name.as_str(), availability))
    })
    .collect();
  let undeclared: Vec<&str> = console
    .list_commands()
    .filter(|command| command.availability.is_none())
    .map(|command| command.name.as_str())
    .collect();

  assert_eq!(declared, DECLARED);
  assert_eq!(undeclared, UNDECLARED);
  assert_eq!(
    console.find_availability("help"),
    Some(CommandAvailability::Shipping),
    "the console's own help is declared too"
  );
}

/// A line the game's own menu, its saves window and the player's keys send names a command every build holds, as
/// X-Ray's menu starts and loads through console lines. The slot, quick use and weapon keys send no line: their acts go
/// to the loop as the player's controls, so a `Cheat` declaration of the same act gates nothing they do. Lines the
/// developer layer sends (the tools' menu bar and panels, the screenshot and Pause keys) may name any; so may Escape
/// ending a free camera flight, which only a cheat starts.
#[test]
fn names_a_shipping_command_in_every_line_the_menu_and_the_players_keys_send() {
  let console: GameConsole = console();
  let mut window: GameSavesWindow = GameSavesWindow::default();
  let mut lines: Vec<String> = [true, false]
    .into_iter()
    .flat_map(GameMainMenu::create_items)
    .filter_map(|item| match item.ask {
      UiMainMenuAsk::Line(line) => Some(line),
      UiMainMenuAsk::Saves => None,
    })
    .collect();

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

  assert_eq!(lines.len(), 8 + 4 + 2 + 2, "{lines:?}");

  for line in lines {
    assert_eq!(
      console.find_availability(&line),
      Some(CommandAvailability::Shipping),
      "'{line}' names no shipping command"
    );
  }
}
