use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_inventory::{InventoryCommand, ItemPlace};
use xrf_game_state::{GameCommandKind, GameControl, GameControlCommand};

use crate::console::commands::inventory::game_inventory_command::GameInventoryCommand;
use crate::console::commands::inventory::game_inventory_drop_active_command::GameInventoryDropActiveCommand;
use crate::console::commands::inventory::game_inventory_drop_command::GameInventoryDropCommand;
use crate::console::commands::inventory::game_inventory_give_command::GameInventoryGiveCommand;
use crate::console::commands::inventory::game_inventory_loadout_command::GameInventoryLoadoutCommand;
use crate::console::commands::inventory::game_inventory_move_command::GameInventoryMoveCommand;
use crate::console::commands::inventory::game_inventory_put_command::GameInventoryPutCommand;
use crate::console::commands::inventory::game_inventory_quick_slot_command::GameInventoryQuickSlotCommand;
use crate::console::commands::inventory::game_inventory_quick_use_command::GameInventoryQuickUseCommand;
use crate::console::commands::inventory::game_inventory_slots_command::GameInventorySlotsCommand;
use crate::console::commands::inventory::game_inventory_take_all_command::GameInventoryTakeAllCommand;
use crate::console::commands::inventory::game_inventory_take_command::GameInventoryTakeCommand;
use crate::console::commands::inventory::game_inventory_use_command::GameInventoryUseCommand;
use crate::console::commands::inventory::game_inventory_wield_command::GameInventoryWieldCommand;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Console commands for inventories, the player's unless an owner id is given. Changes go through the loop, so they are
/// recorded, and refused during replays.
pub(crate) struct GameInventoryCommands;

impl GameInventoryCommands {
  /// Name of the inventory command group.
  pub(crate) const INVENTORY: &'static str = "inventory";

  /// Registers inventory commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameInventoryCommand>());
    registry.register(ConsoleCommand::of::<GameInventorySlotsCommand>());
    registry.register(ConsoleCommand::of::<GameInventoryGiveCommand>());
    registry.register(ConsoleCommand::of::<GameInventoryLoadoutCommand>());
    registry.register(ConsoleCommand::of::<GameInventoryTakeCommand>());
    registry.register(ConsoleCommand::of::<GameInventoryTakeAllCommand>());
    registry.register(ConsoleCommand::of::<GameInventoryPutCommand>());
    registry.register(ConsoleCommand::of::<GameInventoryDropCommand>());
    registry.register(ConsoleCommand::of::<GameInventoryDropActiveCommand>());
    registry.register(ConsoleCommand::of::<GameInventoryUseCommand>());
    registry.register(ConsoleCommand::of::<GameInventoryMoveCommand>());
    registry.register(ConsoleCommand::of::<GameInventoryWieldCommand>());
    registry.register(ConsoleCommand::of::<GameInventoryQuickSlotCommand>());
    registry.register(ConsoleCommand::of::<GameInventoryQuickUseCommand>());
  }

  /// Returns the owner a command acts for: `owner` when given, else the running game's player.
  pub(crate) fn find_owner(line: &GameServerLine<'_>, owner: Option<u64>) -> Option<u64> {
    owner.or_else(|| line.find_player())
  }

  /// Sends `command` to the loop for `owner`, the player unless given, and answers once a tick takes it.
  pub(crate) fn send(line: &mut GameServerLine<'_>, owner: Option<u64>, command: InventoryCommand) -> ConsoleReply {
    let Some(owner) = Self::find_owner(line, owner) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_PLAYER));
    };
    let done: String = Self::describe(owner, &command);

    line.send(
      GameCommandKind::Control(GameControlCommand {
        creature: owner,
        control: GameControl::Inventory(command),
      }),
      &done,
    )
  }

  /// Describes a taken `command` of `owner`'s inventory.
  fn describe(owner: u64, command: &InventoryCommand) -> String {
    match command {
      InventoryCommand::Take { item } => format!("Object {owner} takes item {item}"),
      InventoryCommand::TakeAll { holder } => format!("Object {owner} takes all it may from object {holder}"),
      InventoryCommand::Put { holder, item } => format!("Object {owner} puts item {item} into object {holder}"),
      InventoryCommand::Move { item, slot } => format!(
        "Object {owner} moves item {item} to its {}",
        slot.as_deref().unwrap_or(ItemPlace::PACK)
      ),
      InventoryCommand::Drop { item } => format!("Object {owner} drops item {item}"),
      InventoryCommand::DropActive => format!("Object {owner} drops what it holds in hand"),
      InventoryCommand::Use { item } => format!("Object {owner} uses item {item}"),
      InventoryCommand::SetQuick {
        slot,
        entity: Some(entity),
      } => format!("Object {owner}'s quick slot {slot} names {entity}"),
      InventoryCommand::SetQuick { slot, entity: None } => format!("Object {owner}'s quick slot {slot} is emptied"),
      InventoryCommand::UseQuick { slot } => format!("Object {owner} uses what quick slot {slot} names"),
      InventoryCommand::Activate { slots } if slots.is_empty() => format!("Object {owner} puts everything away"),
      InventoryCommand::Activate { slots } => {
        format!(
          "Object {owner} takes its {} in hand, or puts it away",
          slots.join(" or ")
        )
      }
    }
  }
}
