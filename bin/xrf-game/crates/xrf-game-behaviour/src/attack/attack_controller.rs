use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_contract::{CreatureRequests, ShotAim, WeaponCommand};
use xrf_game_inventory::Inventory;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, RowMut, Store};
use xrf_math::glam::Vec3;

use crate::attack::attack_context::AttackContext;
use crate::attack::attack_order::AttackOrder;
use crate::monster::attack_gait::AttackGait;
use crate::monster::attack_jump::AttackJump;
use crate::monster::creature_attack_definition::CreatureAttackDefinition;
use crate::monster::monster_attack::MonsterAttack;

/// A fixed controller for creatures told to attack, standing in for their decision layer. One with a firearm aims from
/// its eye at its living target's chest and pulls its trigger once a period from the tick it was told, releasing it the
/// next, or reloads in place of a pull while the magazine in its hands is empty. A monster strikes a target in its
/// reach once a period, and leaps at one farther off. What each does it asks through its requests; it goes nowhere to
/// find its target. It keeps no state; the orders and requests are the world's.
pub struct AttackController;

impl AttackController {
  /// Height of a standing stalker's eye over its feet, in metres.
  const EYE_HEIGHT: f32 = 1.6;

  /// Height of a standing target's chest over its feet, in metres.
  const CHEST_HEIGHT: f32 = 1.3;

  /// Has each attacker with an order act at the tick of `time`, in id order; ends the order of one dead or gone or
  /// whose target is, its trigger let go.
  ///
  /// # Errors
  ///
  /// Returns an error when a leap is out of the physics world's range.
  pub fn think(
    time: &LoopTime,
    AttackContext {
      definitions,
      orders,
      objects,
      inventory,
      bodies,
      requests,
      strikes,
    }: AttackContext<'_>,
  ) -> XrfResult<()> {
    let tick: u64 = time.tick;
    let mut ended: Vec<ObjectId> = Vec::new();

    for (attacker, mut order) in orders.iter_mut(tick) {
      if Self::find_aim(objects, attacker, &order).is_none() {
        ended.push(attacker);

        continue;
      }

      let gait: AttackGait = bodies.get_gait(attacker);

      let Some(attack) = Self::find_monster_attack(definitions, objects, attacker, &order) else {
        // Its hands let go as it falls, whatever it was at.
        let command: Option<WeaponCommand> = if gait == AttackGait::Helpless {
          Some(WeaponCommand::Fire { is_down: false })
        } else {
          Self::find_weapon_command(time, &order, objects, inventory, attacker)
        };

        if let Some(command) = command {
          requests.get_mut_or_default(attacker, tick).weapon.push(command);
        }

        continue;
      };

      // Down again, so a throw it takes later is no leap it could strike in.
      if gait != AttackGait::InAir {
        Self::end_jump(&mut order);
      }

      if gait == AttackGait::Helpless {
        continue;
      }

      if let Some(hit) = attack.find_hit(time, &order, gait) {
        strikes.push(hit);

        if gait == AttackGait::InAir {
          Self::end_jump(&mut order);
        }
      } else if gait != AttackGait::InAir
        && let Some(launch) = attack.find_leap(time, &order, bodies)?
      {
        log::debug!("Creature {attacker} leaps at {} at tick {tick}", order.target);
        requests.get_mut_or_default(attacker, tick).launch = Some(launch);
        order.jump = Some(AttackJump { tick, is_over: false });
      }
    }

    for attacker in ended {
      orders.remove(attacker);
      Self::release_trigger(attacker, requests, tick);
    }

    Ok(())
  }

  /// Ends the leap last made under `order`, the row left as it is with none going on.
  fn end_jump(order: &mut RowMut<'_, AttackOrder>) {
    if order.jump.is_some_and(|jump| !jump.is_over)
      && let Some(jump) = &mut order.jump
    {
      jump.is_over = true;
    }
  }

  /// Returns `attacker`'s attack under `order` with its body; `None` for one that is no monster.
  fn find_monster_attack<'a>(
    definitions: &'a BTreeMap<String, Arc<CreatureAttackDefinition>>,
    objects: &ObjectRegistry,
    attacker: ObjectId,
    order: &AttackOrder,
  ) -> Option<MonsterAttack<'a>> {
    Some(MonsterAttack::new(
      definitions.get(&objects.get_records().get(attacker)?.section)?,
      attacker,
      objects.get_place(attacker)?,
      order.target,
      objects.get_records().get(order.target)?.position,
    ))
  }

  /// Returns what `attacker` does with the firearm in its hands under `order` at the tick of `time`.
  fn find_weapon_command(
    time: &LoopTime,
    order: &AttackOrder,
    objects: &ObjectRegistry,
    inventory: Inventory<'_>,
    attacker: ObjectId,
  ) -> Option<WeaponCommand> {
    match time.tick.saturating_sub(order.since) % AttackOrder::PERIOD {
      0 if Self::is_empty(objects, inventory, attacker) => Some(WeaponCommand::Reload),
      0 => Some(WeaponCommand::Fire { is_down: true }),
      1 => Some(WeaponCommand::Fire { is_down: false }),
      _ => None,
    }
  }

  /// Has `attacker` let its trigger go at `tick`, as whatever ends its order must: the order may end between a pull and
  /// its release, and an automatic weapon fires while its trigger is held.
  pub fn release_trigger(attacker: ObjectId, requests: &mut Store<CreatureRequests, Online>, tick: u64) {
    requests
      .get_mut_or_default(attacker, tick)
      .weapon
      .push(WeaponCommand::Fire { is_down: false });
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
