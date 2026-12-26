use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::hud::game_hud_part::GameHudPart;
use crate::hud::game_hud_visibility::GameHudVisibility;

/// Arguments of `hud`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameHudArguments {
  /// The part to show or hide; every part with none
  #[argument(choice)]
  pub(crate) part: Option<GameHudPart>,
  /// Show it on or hide it off; a part named is switched with none
  pub(crate) switch: Option<bool>,
}

/// `hud [part] [on|off]`: lists the HUD's parts, or shows or hides one part or all of them.
///
/// The choice lasts for the run (`GameHudVisibility`). Release runs have it too, as X-Ray has `hud_draw`, `hud_weapon`,
/// `hud_info` and `hud_crosshair`.
pub(crate) struct GameHudCommand;

impl GameHudCommand {
  /// Shows, hides or switches the parts of `arguments`, or only lists every part when it is empty.
  fn switch(visibility: &GameHudVisibility, arguments: GameHudArguments) -> ConsoleAnswer {
    let (parts, shown): (&[GameHudPart], Option<bool>) = match &arguments.part {
      Some(part) => (
        std::slice::from_ref(part),
        Some(arguments.switch.unwrap_or_else(|| !visibility.is_shown(*part))),
      ),
      None => (&GameHudPart::ALL, arguments.switch),
    };

    if let Some(is_shown) = shown {
      visibility.set_shown(parts, is_shown);
    }

    ConsoleAnswer::succeed(parts.iter().map(|part| Self::describe(visibility, *part)).collect())
  }

  /// Describes `part` by the line that sets its current state, such as `hud weapon off`, and its contents.
  fn describe(visibility: &GameHudVisibility, part: GameHudPart) -> String {
    let line: String = Self::create_line(&GameHudArguments {
      part: Some(part),
      switch: Some(visibility.is_shown(part)),
    })
    .unwrap_or_else(|refusal| refusal.to_string());

    format!("{line} - {}", part.describe())
  }
}

impl CommandDeclaration for GameHudCommand {
  const NAME: &'static str = "hud";
  const ABOUT: &'static str = "lists the HUD's parts and whether each shows; with a part shows or hides it, with on \
    or off alone every part";

  type Availability = Release;
  type Arguments = GameHudArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameHudCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameHudArguments) -> ConsoleReply {
    ConsoleReply::Now(Self::switch(state.hud_visibility, arguments))
  }
}
