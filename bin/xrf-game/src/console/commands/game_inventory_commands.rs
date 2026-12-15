use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_inventory::{InventoryCommand, ItemPlace};
use xrf_game_state::{GameCommand, GameControl, GameControlCommand, GameWorldCommand};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::inventory::game_inventory_read::GameInventoryRead;

/// Console commands for inventories, the player's unless an owner id is given. Changes go through the loop, so they are
/// recorded, replayed and refused during replays; the listing reads between ticks.
pub(crate) struct GameInventoryCommands;

impl GameInventoryCommands {
  pub(crate) const INVENTORY: &'static str = "inventory";
  pub(crate) const GIVE: &'static str = "give";
  pub(crate) const TAKE: &'static str = "take";
  pub(crate) const DROP: &'static str = "drop";
  pub(crate) const ACTIVATE: &'static str = "activate";
  pub(crate) const MOVE: &'static str = "move";
  pub(crate) const USE: &'static str = "use";
  pub(crate) const QUICK: &'static str = "quick";
  pub(crate) const QUICK_USE: &'static str = "quick_use";
  pub(crate) const PUT: &'static str = "put";

  /// Registers inventory commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::INVENTORY,
      "[owner]",
      "lists what an owner holds, the player unless an id is given: each item's id, section, place and weight, with \
       the weight carried against the carry limit",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::list(state, argument.unwrap_or_default()),
    ));
    registry.register(ConsoleCommand::new(
      Self::GIVE,
      "<section> [owner]",
      "makes an item of the section in an owner's hands, placed as a take places it, an ammo box full",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        Self::run(state, (Self::GIVE, argument.unwrap_or_default()))
      },
    ));
    registry.register(ConsoleCommand::new(
      Self::TAKE,
      "<item> [owner]",
      "has an owner take an item, to its slot, the belt or the ruck by the item's rules: a free one, the player within \
       2 m, or one out of an open inventory box or a dead stalker's body it searches, the player within 3 m",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        Self::run(state, (Self::TAKE, argument.unwrap_or_default()))
      },
    ));
    registry.register(ConsoleCommand::new(
      Self::DROP,
      "<item> [owner]",
      "drops a held item, the player's half a metre ahead on the ground, a creature's at its feet",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        Self::run(state, (Self::DROP, argument.unwrap_or_default()))
      },
    ));
    registry.register(ConsoleCommand::new(
      Self::MOVE,
      "<item> <slot|belt|ruck> [owner]",
      "moves a held item to a slot by its number, the belt or the ruck, as dragging it in the inventory does, by the \
       item's rules",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        Self::run(state, (Self::MOVE, argument.unwrap_or_default()))
      },
    ));
    registry.register(ConsoleCommand::new(
      Self::USE,
      "<item> [owner]",
      "has a living owner eat, drink or apply a held item at the next tick: one of its uses taken, its effects put on, \
       an item spent released where its section says so",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        Self::run(state, (Self::USE, argument.unwrap_or_default()))
      },
    ));
    registry.register(ConsoleCommand::new(
      Self::QUICK,
      "<1-4> <section|none> [owner]",
      "names an eatable item section in a quick slot, or empties it with none, as dropping an item on the actor \
       menu's quick slot does; the slot keeps the section once none is carried",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        Self::run(state, (Self::QUICK, argument.unwrap_or_default()))
      },
    ));
    registry.register(ConsoleCommand::new(
      Self::QUICK_USE,
      "<1-4> [owner]",
      "uses what a quick slot names as its quick_use key does: the first of its section with a use left on the belt, \
       then in the ruck, at the next tick",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        Self::run(state, (Self::QUICK_USE, argument.unwrap_or_default()))
      },
    ));
    registry.register(ConsoleCommand::new(
      Self::PUT,
      "<holder> <item> [owner]",
      "has a living owner put a held item into an open inventory box or a dead stalker's body, a body's ruck; a box \
       that takes nothing in and a quest item are refused",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        Self::run(state, (Self::PUT, argument.unwrap_or_default()))
      },
    ));
    registry.register(ConsoleCommand::new(
      Self::ACTIVATE,
      "<slot> [owner]",
      "takes a slot in hand, or puts it away when in hand already; slot 0 puts everything away",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        Self::run(state, (Self::ACTIVATE, argument.unwrap_or_default()))
      },
    ));
  }

  /// Lists the inventory of the owner `line` names, the player's for none.
  fn list(state: &GameConsoleState<'_>, line: &str) -> ConsoleReply {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let owner: Option<u64> = match words.next().map(|word| Self::read_id(word, "owner")) {
      None => None,
      Some(Ok(owner)) => Some(owner),
      Some(Err(reason)) => return ConsoleReply::Now(ConsoleAnswer::fail(reason)),
    };

    if let Some(word) = words.next() {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{word}' is more than inventory takes: an owner id alone"
      )));
    }

    state.ask(GameInventoryRead { owner })
  }

  /// Sends the inventory command `name` reads from `line` to the loop.
  fn run(state: &GameConsoleState<'_>, (name, line): (&str, &str)) -> ConsoleReply {
    match Self::read_command(name, line, state.find_player()) {
      Ok(command) => {
        let done: String = Self::describe(&command);

        state.send(command, &done)
      }
      Err(reason) => ConsoleReply::Now(ConsoleAnswer::fail(reason)),
    }
  }

  /// Parses `line` as command `name`'s `<value> [owner]`, `move`'s `<item> <place> [owner]`, `quick`'s
  /// `<slot> <section> [owner]` or a search's `<holder> <item> [owner]`, the owner `player` when unnamed, or says why
  /// it does not read: a give is a world command making the item, every other one the owner's inventory control.
  pub(crate) fn read_command(name: &str, line: &str, player: Option<u64>) -> Result<GameCommand, String> {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let Some(value) = words.next() else {
      return Err(format!(
        "{name} takes {}, then an owner id or none for the player",
        Self::get_value_name(name)
      ));
    };
    // `move` names its place, `quick` its section and `put` its item before the owner.
    let second: &str = if [Self::MOVE, Self::QUICK, Self::PUT].contains(&name) {
      words.next().unwrap_or_default()
    } else {
      ""
    };
    let owner: u64 = match words.next() {
      Some(word) => Self::read_id(word, "owner")?,
      None => player.ok_or_else(|| String::from("No game runs, so there is no player to act for"))?,
    };

    if let Some(word) = words.next() {
      return Err(format!(
        "'{word}' is more than {name} takes: {} and an owner id",
        Self::get_value_name(name)
      ));
    }

    let command: InventoryCommand = match name {
      Self::GIVE => {
        return Ok(GameCommand::World(GameWorldCommand::Give {
          owner,
          section: String::from(value),
        }));
      }
      Self::TAKE => InventoryCommand::Take {
        item: Self::read_id(value, "item")?,
      },
      Self::DROP => InventoryCommand::Drop {
        item: Self::read_id(value, "item")?,
      },
      Self::USE => InventoryCommand::Use {
        item: Self::read_id(value, "item")?,
      },
      Self::MOVE => InventoryCommand::Move {
        item: Self::read_id(value, "item")?,
        place: Self::read_place(second)?,
      },
      Self::QUICK => InventoryCommand::SetQuick {
        slot: Self::read_quick(value)?,
        section: match second {
          "" => {
            return Err(String::from(
              "quick takes a quick slot, then an item section or none to empty it",
            ));
          }
          "none" => None,
          section => Some(String::from(section)),
        },
      },
      Self::PUT => InventoryCommand::Put {
        holder: Self::read_id(value, "holder")?,
        item: Self::read_id(second, "item")?,
      },
      Self::QUICK_USE => InventoryCommand::UseQuick {
        slot: Self::read_quick(value)?,
      },
      _ => InventoryCommand::Activate {
        slot: value
          .parse::<u8>()
          .map_err(|_| format!("'{value}' is no slot: give its number, 0 for none"))?,
      },
    };

    Ok(GameCommand::Control(GameControlCommand {
      creature: owner,
      control: GameControl::Inventory(command),
    }))
  }

  /// Returns what command `name` takes first.
  fn get_value_name(name: &str) -> &'static str {
    match name {
      Self::GIVE => "an item section",
      Self::ACTIVATE => "a slot number",
      Self::MOVE => "an item id and a slot number, belt or ruck",
      Self::QUICK => "a quick slot from 1 to 4 and an item section or none",
      Self::QUICK_USE => "a quick slot from 1 to 4",
      Self::PUT => "a holder id and an item id",
      _ => "an item id",
    }
  }

  /// Parses `word` as a place: a slot number from 1, `belt` or `ruck`.
  fn read_place(word: &str) -> Result<ItemPlace, String> {
    match word {
      "belt" => Ok(ItemPlace::Belt),
      "ruck" => Ok(ItemPlace::Ruck),
      _ => word
        .parse::<u8>()
        .ok()
        .filter(|slot| *slot > 0)
        .map(ItemPlace::Slot)
        .ok_or_else(|| format!("'{word}' is no place: give a slot number from 1, belt or ruck")),
    }
  }

  /// Parses `word` as a quick slot's number, which the inventory checks from 1 to 4.
  fn read_quick(word: &str) -> Result<u8, String> {
    word
      .parse::<u8>()
      .map_err(|_| format!("'{word}' is no quick slot: give its number from 1 to 4"))
  }

  /// Parses `word` as the object id of a `role`.
  fn read_id(word: &str, role: &str) -> Result<u64, String> {
    word
      .parse::<u64>()
      .map_err(|_| format!("'{word}' is no {role} id: give the number find or inventory shows"))
  }

  /// Describes `command` taken, as [`Self::read_command`] reads it.
  fn describe(command: &GameCommand) -> String {
    match command {
      GameCommand::World(GameWorldCommand::Give { owner, section }) => format!("Object {owner} is given a {section}"),
      GameCommand::Control(GameControlCommand {
        creature,
        control: GameControl::Inventory(command),
      }) => Self::describe_inventory(*creature, command),
      // `read_command` reads no other command.
      GameCommand::Control(_) | GameCommand::World(_) => String::from("The command is sent"),
    }
  }

  /// Describes `owner`'s inventory `command` taken.
  fn describe_inventory(owner: u64, command: &InventoryCommand) -> String {
    match command {
      InventoryCommand::Take { item } => format!("Object {owner} takes item {item}"),
      InventoryCommand::Put { holder, item } => format!("Object {owner} puts item {item} into object {holder}"),
      InventoryCommand::Move { item, place } => format!("Object {owner} moves item {item} to its {place}"),
      InventoryCommand::Drop { item } => format!("Object {owner} drops item {item}"),
      InventoryCommand::Use { item } => format!("Object {owner} uses item {item}"),
      InventoryCommand::SetQuick {
        slot,
        section: Some(section),
      } => format!("Object {owner}'s quick slot {slot} names {section}"),
      InventoryCommand::SetQuick { slot, section: None } => format!("Object {owner}'s quick slot {slot} is emptied"),
      InventoryCommand::UseQuick { slot } => format!("Object {owner} uses what quick slot {slot} names"),
      InventoryCommand::Activate { slot: 0 } => format!("Object {owner} puts everything away"),
      InventoryCommand::Activate { slot } => format!("Object {owner} takes slot {slot} in hand, or puts it away"),
    }
  }
}
