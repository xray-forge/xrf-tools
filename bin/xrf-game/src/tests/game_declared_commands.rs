use std::fmt::Debug;

use xrf_game_ui::{UiMainMenuAsk, UiSavesAction};
use xrf_game_wire::{CommandAvailability, CommandDeclaration, CommandKind, CommandNoArguments, CommandValues};

use crate::console::commands::pace::game_pause_arguments::GamePauseArguments;
use crate::console::commands::pace::game_pause_command::GamePauseCommand;
use crate::console::commands::pace::game_step_arguments::GameStepArguments;
use crate::console::commands::pace::game_step_command::GameStepCommand;
use crate::console::commands::play::game_menu_arguments::GameMenuArguments;
use crate::console::commands::play::game_menu_command::GameMenuCommand;
use crate::console::commands::play::game_quit_command::GameQuitCommand;
use crate::console::commands::play::game_start_arguments::GameStartArguments;
use crate::console::commands::play::game_start_command::GameStartCommand;
use crate::console::commands::play::game_stop_command::GameStopCommand;
use crate::console::commands::save::game_load_arguments::GameLoadArguments;
use crate::console::commands::save::game_load_command::GameLoadCommand;
use crate::console::commands::save::game_save_arguments::GameSaveArguments;
use crate::console::commands::save::game_save_command::GameSaveCommand;
use crate::console::commands::save::game_saves_command::GameSavesCommand;
use crate::console::commands::save::game_saves_delete_arguments::GameSavesDeleteArguments;
use crate::console::commands::save::game_saves_delete_command::GameSavesDeleteCommand;
use crate::console::commands::settings::game_bind_arguments::GameBindArguments;
use crate::console::commands::settings::game_bind_command::GameBindCommand;
use crate::console::commands::settings::game_settings_list_arguments::GameSettingsListArguments;
use crate::console::commands::settings::game_settings_list_command::GameSettingsListCommand;
use crate::console::commands::settings::game_settings_save_command::GameSettingsSaveCommand;
use crate::console::commands::time::game_time_factor_arguments::GameTimeFactorArguments;
use crate::console::commands::time::game_time_factor_command::GameTimeFactorCommand;
use crate::console::commands::time::game_time_of_day_arguments::GameTimeOfDayArguments;
use crate::console::commands::time::game_time_of_day_command::GameTimeOfDayCommand;
use crate::console::context::game_console_pace::GameConsolePace;
use crate::console::game_console::GameConsole;
use crate::input::game_binding_press::GameBindingPress;
use crate::overlay::game_overlay::GameOverlay;
use crate::screen::game_main_menu::GameMainMenu;
use crate::screen::game_saves_window::GameSavesWindow;
use crate::tests::fixtures::console;

/// Every declared command by its whole name with the availability it states, the console's and the tools' alike.
const DECLARED: [(&str, CommandAvailability); 15] = [
  ("bind", CommandAvailability::Shipping),
  ("load", CommandAvailability::Shipping),
  ("menu", CommandAvailability::Shipping),
  ("pause", CommandAvailability::Cheat),
  ("quit", CommandAvailability::Shipping),
  ("save", CommandAvailability::Shipping),
  ("saves", CommandAvailability::Shipping),
  ("saves delete", CommandAvailability::Shipping),
  ("settings list", CommandAvailability::Shipping),
  ("settings save", CommandAvailability::Shipping),
  ("start", CommandAvailability::Shipping),
  ("step", CommandAvailability::Cheat),
  ("stop", CommandAvailability::Shipping),
  ("time", CommandAvailability::Cheat),
  ("time factor", CommandAvailability::Cheat),
];

/// The commands still made from closures over their text, which state no availability: one leaves this list for
/// [`DECLARED`] as it is declared, and a new command is declared rather than added here.
const UNDECLARED: [&str; 44] = [
  "activate",
  "alife_events",
  "alife_status",
  "attack",
  "debug_view",
  "draw",
  "drop",
  "find",
  "frame_times",
  "free_camera",
  "give",
  "goto",
  "hooks",
  "inspect",
  "inventory",
  "jump_to_level",
  "log_level",
  "main_times",
  "move",
  "music",
  "music_list",
  "noclip",
  "panel",
  "patrol_list",
  "pose",
  "put",
  "quick",
  "quick_use",
  "screenshot",
  "set_music",
  "set_patrol_path",
  "set_weather",
  "set_weather_fx",
  "spawn",
  "state_check",
  "status",
  "take",
  "tick_times",
  "tools",
  "use",
  "weapon",
  "weather",
  "weather_list",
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
/// X-Ray's menu starts and loads through console lines. Lines the developer layer sends (the tools' menu bar and
/// panels, the screenshot and Pause keys) may name any; so may Escape ending a free camera flight, which only a cheat
/// starts.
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
