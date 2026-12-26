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
  /// Routes a control `command` to its creature. Input and heading change its intent, a use and firearm commands join
  /// its requests for the next step, and an inventory change goes to its inventory.
  ///
  /// # Errors
  ///
  /// Returns an error and changes nothing for an id without an object, for a creature without an intent (except
  /// inventory changes), and for what the inventory refuses.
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

  /// Changes the requests of `creature` with `ask` at the current tick.
  ///
  /// # Errors
  ///
  /// Returns an error and changes nothing for a creature without an intent.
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

  /// Changes the intent of `creature` with `change` at the current tick.
  ///
  /// # Errors
  ///
  /// Returns an error and changes nothing for a creature without an intent.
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
