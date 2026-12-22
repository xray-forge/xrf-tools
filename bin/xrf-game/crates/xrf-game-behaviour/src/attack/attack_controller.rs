use xrf_game_contract::{ShotAim, WeaponCommand};
use xrf_game_inventory::Inventory;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::attack::attack_context::AttackContext;
use crate::attack::attack_order::AttackOrder;

/// A fixed controller for creatures told to attack, standing in for their decision layer: each living attacker aims
/// from its eye at its living target's chest and pulls its trigger once a period from the tick it was told, releasing
/// it the next, or reloads in place of a pull while the magazine in its hands is empty, its commands through its
/// requests. Its aim is asked of it as the attacker's intent is written. It keeps no state; the orders and requests are
/// the world's.
pub struct AttackController;

impl AttackController {
  /// Ticks between two pulls of the trigger.
  pub const PERIOD: u64 = 50;

  /// Height of a standing stalker's eye over its feet, in metres.
  const EYE_HEIGHT: f32 = 1.6;

  /// Height of a standing target's chest over its feet, in metres.
  const CHEST_HEIGHT: f32 = 1.3;

  /// Writes any command each attacker with an order gives its weapon at the tick of `time` into its requests, in id
  /// order; nothing for an attacker or target dead or gone.
  pub fn think(
    time: &LoopTime,
    AttackContext {
      orders,
      objects,
      inventory,
      requests,
    }: AttackContext<'_>,
  ) {
    let tick: u64 = time.tick;

    for (attacker, order) in orders.iter() {
      if Self::find_aim(objects, attacker, order).is_none() {
        continue;
      }

      let command: Option<WeaponCommand> = match tick.saturating_sub(order.since) % Self::PERIOD {
        0 if Self::is_empty(objects, inventory, attacker) => Some(WeaponCommand::Reload),
        0 => Some(WeaponCommand::Fire { is_down: true }),
        1 => Some(WeaponCommand::Fire { is_down: false }),
        _ => None,
      };

      if let Some(command) = command {
        requests.get_mut_or_default(attacker, tick).weapon.push(command);
      }
    }
  }

  /// Whether the firearm in `holder`'s hands has no round loaded; false with no firearm in hand.
  fn is_empty(objects: &ObjectRegistry, inventory: Inventory<'_>, holder: ObjectId) -> bool {
    inventory
      .get_active_item(objects, holder)
      .and_then(|item| objects.get_weapons().get(item))
      .is_some_and(|weapon| weapon.rounds == 0)
  }

  /// Returns the aim of `attacker` under `order`, from its eye at its target's chest; `None` when either is dead or has
  /// no record.
  pub fn find_aim(objects: &ObjectRegistry, attacker: ObjectId, order: &AttackOrder) -> Option<ShotAim> {
    let target: ObjectId = order.target;

    if !objects.is_alive(attacker) || !objects.is_alive(target) {
      return None;
    }

    let origin: Vec3 = objects.get_records().get(attacker)?.position + Vec3::Y * Self::EYE_HEIGHT;
    let chest: Vec3 = objects.get_records().get(target)?.position + Vec3::Y * Self::CHEST_HEIGHT;

    Some(ShotAim {
      origin,
      direction: (chest - origin).normalize_or(Vec3::Z),
    })
  }
}
