use std::str::SplitWhitespace;
use std::sync::mpsc::{self, Receiver, Sender};

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_save::SaveName;

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_load_ask::GameLoadAsk;
use crate::save::game_save_answer::GameSaveAnswer;
use crate::save::game_save_ask::GameSaveAsk;

/// Console `save` and `load`. They belong to presentation, so they work while paused; a save copies the state between
/// ticks and writes it off the loop's thread, a load reads off the main thread and puts the save in place between
/// ticks, or opens it from its spawn when it stands elsewhere. Each answers once done; the quick save and quick load
/// keys and the menu run them as lines.
pub(crate) struct GameSaveCommands;

impl GameSaveCommands {
  pub(crate) const SAVE: &'static str = "save";
  pub(crate) const LOAD: &'static str = "load";

  /// Registers the save and load commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::SAVE,
      "[name]",
      "saves the running game as name, or as the next of three quick saves",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::save(state, argument.unwrap_or_default()),
    ));
    registry.register(ConsoleCommand::new(
      Self::LOAD,
      "[name]",
      "loads save name, or the newest quick save: in place of the running game on its level, else from its spawn",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::load(state, argument.unwrap_or_default()),
    ));
  }

  /// Asks play to save the running game under the name `line` gives, the next quick save by default.
  fn save(state: &mut GameConsoleState<'_>, line: &str) -> ConsoleReply {
    let name: Option<SaveName> = match Self::read_name(line, Self::SAVE) {
      Ok(name) => name,
      Err(answer) => return ConsoleReply::Now(answer),
    };

    if state.game.is_none() {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameConsoleState::NO_GAME));
    }

    let (reply, answer): (Sender<GameSaveAnswer>, Receiver<GameSaveAnswer>) = mpsc::channel();

    state.effects.push(GameConsoleEffect::Save(GameSaveAsk { name, reply }));

    ConsoleReply::later(answer, |answer: GameSaveAnswer| match answer {
      Ok(written) => ConsoleAnswer::succeed(written.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("The game was not saved: {reason}")),
    })
  }

  /// Asks play to load the save `line` names, the newest quick save by default.
  fn load(state: &mut GameConsoleState<'_>, line: &str) -> ConsoleReply {
    let name: Option<SaveName> = match Self::read_name(line, Self::LOAD) {
      Ok(name) => name,
      Err(answer) => return ConsoleReply::Now(answer),
    };
    let (reply, answer): (Sender<GameLoadAnswer>, Receiver<GameLoadAnswer>) = mpsc::channel();

    state.effects.push(GameConsoleEffect::Load(GameLoadAsk { name, reply }));

    ConsoleReply::later(answer, |answer: GameLoadAnswer| match answer {
      Ok(outcome) => ConsoleAnswer::succeed(outcome.describe()),
      Err(reason) => ConsoleAnswer::fail(format!("No save was loaded: {reason}")),
    })
  }

  /// Reads the optional save name of `command`'s `line`, refusing a name a save cannot have and extra words.
  fn read_name(line: &str, command: &str) -> Result<Option<SaveName>, ConsoleAnswer> {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let name: Option<SaveName> = words
      .next()
      .map(SaveName::new)
      .transpose()
      .map_err(|error| ConsoleAnswer::fail(format!("No save can be named so: {error}")))?;

    match words.next() {
      Some(extra) => Err(ConsoleAnswer::fail(format!(
        "'{extra}' is past what {command} takes: one name"
      ))),
      None => Ok(name),
    }
  }
}
