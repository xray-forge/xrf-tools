use xrf_game_contract::CreatureIntent;
use xrf_game_objects::ObjectId;
use xrf_game_world::RowMut;

use crate::state::game_control::GameControl;
use crate::state::game_control_command::GameControlCommand;
use crate::state::game_control_error::GameControlError;
use crate::state::game_error::GameError;
use crate::state::game_state::GameState;

impl GameState {
  /// Routes a control `command` to the creature it names: held input, the heading and the firearm's asks to its intent,
  /// which its controller reads next tick, a use to the next step's interact, and an inventory change to its inventory.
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
      GameControl::Weapon(command) => self.change_intent(id, |intent| intent.weapon.push(command)),
      GameControl::Inventory(command) => self.apply_inventory(id, command).map_err(GameError::Inventory),
      GameControl::Use => self.ask_use(id),
    }
  }

  /// Asks `creature`'s use of what it looks at of the step these commands come before, whose interact resolves it;
  /// no stored row changes, so a use meeting nothing digests as none.
  ///
  /// # Errors
  ///
  /// Refuses, changing nothing, a creature with no intent.
  fn ask_use(&mut self, creature: ObjectId) -> Result<(), GameError> {
    if !self.world.stores.intents.contains(creature) {
      return Err(GameError::Control(GameControlError::NoIntent {
        creature: creature.get_raw(),
      }));
    }

    self.use_asks.push(creature);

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
