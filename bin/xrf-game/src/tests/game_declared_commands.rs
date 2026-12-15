use std::fmt::Debug;

use xrf_game_wire::{CommandAvailability, CommandDeclaration, CommandValues};

use crate::console::commands::pace::game_pause_arguments::GamePauseArguments;
use crate::console::commands::pace::game_pause_command::GamePauseCommand;
use crate::console::commands::pace::game_step_arguments::GameStepArguments;
use crate::console::commands::pace::game_step_command::GameStepCommand;
use crate::console::commands::time::game_time_factor_arguments::GameTimeFactorArguments;
use crate::console::commands::time::game_time_factor_command::GameTimeFactorCommand;
use crate::console::commands::time::game_time_of_day_arguments::GameTimeOfDayArguments;
use crate::console::commands::time::game_time_of_day_command::GameTimeOfDayCommand;
use crate::console::context::game_console_pace::GameConsolePace;
use crate::console::game_console::GameConsole;
use crate::tests::fixtures::console;

/// Every declared command by name with the availability it states, the console's and the tools' alike.
const DECLARED: [(&str, CommandAvailability); 4] = [
  ("al_time_factor", CommandAvailability::Cheat),
  ("game_time", CommandAvailability::Cheat),
  ("pause", CommandAvailability::Cheat),
  ("step", CommandAvailability::Cheat),
];

/// The commands still made from closures over their text, which state no availability: one leaves this list for
/// [`DECLARED`] as it is declared, and a new command is declared rather than added here.
const UNDECLARED: [&str; 56] = [
  "activate",
  "alife_events",
  "alife_status",
  "attack",
  "bind",
  "bind_sec",
  "cfg_save",
  "debug_view",
  "delete_save",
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
  "load",
  "log_level",
  "main_times",
  "menu",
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
  "quit",
  "save",
  "saves",
  "screenshot",
  "sensitivity",
  "set_music",
  "set_patrol_path",
  "set_weather",
  "set_weather_fx",
  "spawn",
  "start",
  "state_check",
  "status",
  "stop",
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
}
