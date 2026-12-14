use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_weapons::{WeaponDifficulty, WeaponHolder};

use crate::creature::attack_order::AttackOrder;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_attack_error::GameAttackError;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Gives creature `command.attacker` the order to attack its target from this tick, making it a holder of firearms
  /// hitting at the master's power if it was none, as monolith's NPCs fire `fvHitPower[egdMaster]`; or takes its order
  /// back when the command names no target, leaving its hands as they are.
  ///
  /// # Errors
  ///
  /// Refuses an attacker that is no online creature and a target that is no creature.
  pub(crate) fn attack(&mut self, command: GameAttackCommand) -> Result<(), GameAttackError> {
    let tick: u64 = self.progress.time.get_tick();
    let objects: &ObjectRegistry = &self.world.objects;
    let attacker: ObjectId = ObjectId::of_raw(command.attacker)
      .filter(|id| objects.get_creatures().contains(*id) && objects.get_online().contains(*id))
      .ok_or(GameAttackError::NoAttacker {
        attacker: command.attacker,
      })?;
    let Some(raw) = command.target else {
      self.world.stores.attacks.remove(attacker);

      return Ok(());
    };
    let target: ObjectId = ObjectId::of_raw(raw)
      .filter(|id| objects.get_creatures().contains(*id))
      .ok_or(GameAttackError::NoTarget { target: raw })?;
    let stores: &mut GameStores = &mut self.world.stores;

    if !stores.weapons.holders.contains(attacker) {
      stores
        .weapons
        .holders
        .insert(attacker, WeaponHolder::new(WeaponDifficulty::Master), tick);
    }

    stores
      .attacks
      .insert(attacker, AttackOrder { target, since: tick }, tick);

    Ok(())
  }
}
