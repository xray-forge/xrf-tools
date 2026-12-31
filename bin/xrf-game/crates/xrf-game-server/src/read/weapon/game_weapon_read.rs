use xrf_game_console::ConsoleAnswer;
use xrf_game_inventory::Inventory;
use xrf_game_loop::{LoopModelRead, LoopStepper};
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_state::{GameHandFrame, GameState, GameWeaponModel, GameWeaponModelRead};
use xrf_game_weapons::{
  WeaponConfig, WeaponConfigKey, WeaponConfigs, WeaponHolder, WeaponLaunch, WeaponModifiers, Weapons,
};

use crate::read::game_read::GameRead;
use crate::read::weapon::game_weapon_attribute_reading::GameWeaponAttributeReading;
use crate::read::weapon::game_weapon_report::GameWeaponReport;

/// Read of `weapon`: the player's drawn weapon with its attributes and recoil; `None` with none drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameWeaponRead;

impl GameRead for GameWeaponRead {
  type Report = Option<GameWeaponReport>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Option<GameWeaponReport> {
    let state: &GameState = stepper.get_state();
    let hand: GameHandFrame = state.get_hand_frame()?;
    let holder: &WeaponHolder = state.world.stores.weapons.holders.get(state.world.player)?;

    let configs: &WeaponConfigs = &state.static_data.weapons;
    let config: &WeaponConfig = configs.find(&hand.config)?;
    let objects: &ObjectRegistry = &state.world.objects;
    let inventory: Inventory<'_> = state.get_inventory();
    let modifiers: WeaponModifiers<'_> = WeaponModifiers {
      registry: &state.static_data.attributes,
      objects,
      worn: &inventory,
      fitted_item: hand.hand.get_fitted_item(),
      holder: state.world.player,
      holder_row: state.world.stores.attributes.get(state.world.player),
    };
    let fitted: Vec<ObjectId> = hand
      .hand
      .get_fitted_item()
      .map(|item| inventory.list_fitted(objects, item))
      .unwrap_or_default();

    let weapon: GameWeaponModel = GameWeaponModelRead.build(state)?;
    let launch: Option<(EntityName, WeaponLaunch)> = weapon.ammo.as_ref().and_then(|ammo| {
      let projectile: EntityName = EntityName::new(configs.get_ammo(ammo).projectile.as_ref()?.get_name());

      Some((projectile, config.launch?))
    });

    Some(GameWeaponReport {
      launch,
      is_suppressed: Weapons::is_suppressed(configs, config, objects, &fitted),
      throw: config.throw,
      strike: config.strike.clone(),
      second_strike: configs
        .find(&WeaponConfigKey {
          is_secondary: true,
          ..hand.config.clone()
        })
        .filter(|_| !hand.config.is_secondary)
        .and_then(|config| config.strike.clone()),
      attributes: GameWeaponAttributeReading::list(&modifiers, config, hand.hand.is_aiming),
      recoil: holder
        .recoil
        .filter(|recoil| recoil.weapon == hand.hand.item)
        .map_or((0.0, 0.0), |recoil| (recoil.vertical, recoil.horizontal)),
      sight_entity: hand
        .sight
        .as_ref()
        .and_then(|sight| objects.get_entity(sight.item?))
        .cloned(),
      weapon,
      hand,
    })
  }

  fn describe(report: Option<GameWeaponReport>) -> ConsoleAnswer {
    match report {
      Some(report) => ConsoleAnswer::succeed(report.describe()),
      None => ConsoleAnswer::fail("The player has no weapon drawn: take one with 'inventory wield <slot>'"),
    }
  }
}
