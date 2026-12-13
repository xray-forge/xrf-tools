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
use crate::save::game_save_delete_answer::GameSaveDeleteAnswer;
use crate::save::game_save_delete_ask::GameSaveDeleteAsk;
use crate::save::game_save_entry::GameSaveEntry;
use crate::save::game_save_listing::GameSaveListing;
use crate::save::game_saves_listed::GameSavesListed;

/// Console `save`, `load`, `saves` and `delete_save`. They belong to presentation, so they work while paused; a save
/// copies the state between ticks and writes it off the loop's thread, a load reads off the main thread and puts the
/// save in place between ticks, or opens it from its spawn when it stands elsewhere, and a listing or deletion runs off
/// the main thread too. Each answers once done; the quick save and load keys, the menu and its saves window run them as
/// lines. A save's name is the rest of the line, spaces and all, as X-Ray's `save` takes it.
pub(crate) struct GameSaveCommands;

impl GameSaveCommands {
  pub(crate) const SAVE: &'static str = "save";
  pub(crate) const LOAD: &'static str = "load";
  pub(crate) const SAVES: &'static str = "saves";
  pub(crate) const DELETE: &'static str = "delete_save";

  /// Creates the line saving the game played as `name`.
  pub(crate) fn create_save_line(name: &str) -> String {
    format!("{} {name}", Self::SAVE)
  }

  /// Creates the line loading save `name`.
  pub(crate) fn create_load_line(name: &str) -> String {
    format!("{} {name}", Self::LOAD)
  }

  /// Creates the line deleting save `name`.
  pub(crate) fn create_delete_line(name: &str) -> String {
    format!("{} {name}", Self::DELETE)
  }

  /// Registers the save commands.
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
      "loads save name, or the last save written, as X-Ray's load_last_save: in place of the running game on its \
       level, else from its spawn",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::load(state, argument.unwrap_or_default()),
    ));
    registry.register(ConsoleCommand::new(
      Self::SAVES,
      "",
      "lists the saves, newest first: each one's level, time of day, tick and age, or why it does not read",
      |state: &mut GameConsoleState<'_>, _: Option<&str>| Self::list(state),
    ));
    registry.register(ConsoleCommand::new(
      Self::DELETE,
      "<name>",
      "deletes save name and its backup",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::delete(state, argument.unwrap_or_default()),
    ));
  }

  /// Asks play to save the running game under the name `line` gives, the next quick save by default.
  fn save(state: &mut GameConsoleState<'_>, line: &str) -> ConsoleReply {
    let name: Option<SaveName> = match Self::read_name(line) {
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

  /// Asks play to load the save `line` names, the last save written by default.
  fn load(state: &mut GameConsoleState<'_>, line: &str) -> ConsoleReply {
    let name: Option<SaveName> = match Self::read_name(line) {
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

  /// Asks play to list the saves, answering a line each.
  fn list(state: &mut GameConsoleState<'_>) -> ConsoleReply {
    let (reply, answer): (Sender<GameSavesListed>, Receiver<GameSavesListed>) = mpsc::channel();

    state.effects.push(GameConsoleEffect::ListSaves(reply));

    ConsoleReply::later(answer, |answer: GameSavesListed| match answer {
      Ok(entries) if entries.is_empty() => ConsoleAnswer::succeed(vec![String::from("No saves")]),
      Ok(entries) => {
        let now: u64 = GameSaveListing::get_now_unix_ms();

        ConsoleAnswer::succeed(
          entries
            .iter()
            .map(|entry: &GameSaveEntry| {
              format!(
                "{}: {}",
                entry.listing.name.as_str(),
                GameSaveListing::describe(&entry.listing, now)
              )
            })
            .collect(),
        )
      }
      Err(reason) => ConsoleAnswer::fail(format!("No saves were listed: {reason}")),
    })
  }

  /// Asks play to delete the save `line` names.
  fn delete(state: &mut GameConsoleState<'_>, line: &str) -> ConsoleReply {
    let name: SaveName = match Self::read_name(line) {
      Ok(Some(name)) => name,
      Ok(None) => return ConsoleReply::Now(ConsoleAnswer::fail("Name the save to delete")),
      Err(answer) => return ConsoleReply::Now(answer),
    };
    let (reply, answer): (Sender<GameSaveDeleteAnswer>, Receiver<GameSaveDeleteAnswer>) = mpsc::channel();

    state
      .effects
      .push(GameConsoleEffect::DeleteSave(GameSaveDeleteAsk { name, reply }));

    ConsoleReply::later(answer, |answer: GameSaveDeleteAnswer| match answer {
      Ok(name) => ConsoleAnswer::succeed(vec![format!("Deleted '{}'", name.as_str())]),
      Err(reason) => ConsoleAnswer::fail(format!("No save was deleted: {reason}")),
    })
  }

  /// Reads the optional save name `line` gives, all of it trimmed, refusing a name a save cannot have.
  fn read_name(line: &str) -> Result<Option<SaveName>, ConsoleAnswer> {
    let line: &str = line.trim();

    if line.is_empty() {
      return Ok(None);
    }

    SaveName::new(line)
      .map(Some)
      .map_err(|error| ConsoleAnswer::fail(format!("No save can be named so: {error}")))
  }
}
