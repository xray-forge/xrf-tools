use xrf_game_behaviour::{AttackController, AttackOrder};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_weapons::WeaponHolder;

use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_attack_error::GameAttackError;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Gives creature `command.attacker` the order to attack its target from this tick, making it a holder of firearms
  /// if it was none and is no monster, whose shots carry the master's power as every holder's but the player's do; or
  /// takes its order back when the command names no target, its trigger let go and its hands left as they are.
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
      let GameStores { attacks, requests, .. } = &mut self.world.stores;

      if attacks.remove(attacker).is_some() {
        AttackController::release_trigger(attacker, requests, tick);
      }

      return Ok(());
    };
    let target: ObjectId = ObjectId::of_raw(raw)
      .filter(|id| objects.get_creatures().contains(*id))
      .ok_or(GameAttackError::NoTarget { target: raw })?;
    let is_monster: bool = objects
      .get_records()
      .get(attacker)
      .is_some_and(|record| self.static_data.monster_attacks.contains_key(&record.section));
    let stores: &mut GameStores = &mut self.world.stores;

    if !is_monster && !stores.weapons.holders.contains(attacker) {
      stores.weapons.holders.insert(attacker, WeaponHolder::default(), tick);
    }

    stores.attacks.insert(attacker, AttackOrder::new(target, tick), tick);

    Ok(())
  }
}
