use xrf_game_contract::{CreatureIntent, CreatureRequests};
use xrf_game_objects::ObjectId;
use xrf_game_world::RowMut;

use crate::state::game_control::GameControl;
use crate::state::game_control_command::GameControlCommand;
use crate::state::game_control_error::GameControlError;
use crate::state::game_error::GameError;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Routes a control `command` to the creature it names: held input and the heading to its intent, a use and the
  /// firearm's commands to its requests, which the next step takes, and an inventory change to its inventory.
  ///
  /// # Errors
  ///
  /// Refuses, changing nothing, an id naming no object, every control but an inventory change for a creature with no
  /// intent, and what the inventory refuses.
  pub(crate) fn apply_control(&mut self, command: GameControlCommand) -> Result<(), GameError> {
    let GameControlCommand { creature, control } = command;
    let id: ObjectId = ObjectId::of_raw(creature)
      .filter(|id| self.world.objects.get_records().get(*id).is_some())
      .ok_or(GameError::Control(GameControlError::NoObject { creature }))?;

    match control {
      GameControl::Input(input) => self.change_intent(id, |intent| intent.input.apply(input.kind)),
      GameControl::Face(heading) => self.change_intent(id, |intent| intent.heading = heading),
      GameControl::Weapon(command) => self.request(id, |requests| requests.weapon.push(command)),
      GameControl::Inventory(command) => self.apply_inventory(id, command).map_err(GameError::Inventory),
      GameControl::Use => self.request(id, CreatureRequests::press_use),
    }
  }

  /// Adds to `creature`'s requests by `ask` at the current tick.
  ///
  /// # Errors
  ///
  /// Refuses, changing nothing, a creature with no intent.
  fn request(&mut self, creature: ObjectId, ask: impl FnOnce(&mut CreatureRequests)) -> Result<(), GameError> {
    let tick: u64 = self.progress.time.get_tick();
    let GameStores { intents, requests, .. } = &mut self.world.stores;

    if !intents.contains(creature) {
      return Err(GameError::Control(GameControlError::NoIntent {
        creature: creature.get_raw(),
      }));
    }

    ask(&mut requests.get_mut_or_default(creature, tick));

    Ok(())
  }

  /// Changes `creature`'s intent by `change` at the current tick.
  ///
  /// # Errors
  ///
  /// Refuses, changing nothing, a creature with no intent.
  fn change_intent(&mut self, creature: ObjectId, change: impl FnOnce(&mut CreatureIntent)) -> Result<(), GameError> {
    let tick: u64 = self.progress.time.get_tick();
    let mut intent: RowMut<'_, CreatureIntent> =
      self
        .world
        .stores
        .intents
        .get_mut(creature, tick)
        .ok_or(GameError::Control(GameControlError::NoIntent {
          creature: creature.get_raw(),
        }))?;

    change(&mut intent);

    Ok(())
  }
}
