use std::cmp::Reverse;
use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_contract::{CreatureRequests, ItemType, ShotAim, WeaponCommand};
use xrf_game_inventory::Inventory;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};
use xrf_game_world::{Online, RowMut, Store};
use xrf_math::glam::Vec3;

use crate::attack::attack_context::AttackContext;
use crate::attack::attack_order::AttackOrder;
use crate::monster::attack_gait::AttackGait;
use crate::monster::attack_jump::AttackJump;
use crate::monster::creature_attack_definition::CreatureAttackDefinition;
use crate::monster::monster_attack::MonsterAttack;

/// Fixed controller of creatures ordered to attack, used until they have a decision layer.
///
/// A creature with a firearm aims from its eye at its target's chest. Once every [`AttackOrder::PERIOD`] ticks it
/// presses the trigger, releasing it on the next tick, or reloads when the magazine is empty. With empty hands, or
/// something else in them, it first takes in hand the most expensive firearm it carries, and without one it does
/// nothing: whether a knife reaches or a grenade is worth throwing takes a decision. A monster strikes a target in
/// reach once a period and leaps at one farther away. The controller never moves a creature toward its target, and it
/// keeps no state.
pub struct AttackController;

impl AttackController {
  /// Height of a standing stalker's eye above its feet, in metres.
  const EYE_HEIGHT: f32 = 1.6;

  /// Height of a standing target's chest above its feet, in metres.
  const CHEST_HEIGHT: f32 = 1.3;

  /// Runs every attack order at the tick of `time`, in id order.
  ///
  /// An order ends when its attacker or target is dead or gone, and the attacker then releases its trigger.
  ///
  /// # Errors
  ///
  /// Returns an error when a leap is outside the physics world's range.
  pub fn think(
    time: &LoopTime,
    AttackContext {
      definitions,
      damage_types,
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
        // A creature that falls or staggers releases its trigger.
        let command: Option<WeaponCommand> = if gait == AttackGait::Helpless {
          Some(WeaponCommand::Fire { is_down: false })
        } else if order.find_turn(tick).is_some()
          && let Some(firearm) = Self::find_firearm_to_equip(objects, inventory, attacker)
        {
          requests.get_mut_or_default(attacker, tick).equip = Some(firearm);

          None
        } else {
          Self::find_weapon_command(time, &order, objects, inventory, attacker)
        };

        if let Some(command) = command {
          requests.get_mut_or_default(attacker, tick).weapon.push(command);
        }

        continue;
      };

      // The leap ends on landing, so a later throw through the air cannot strike.
      if gait != AttackGait::InAir {
        Self::end_jump(&mut order);
      }

      if gait == AttackGait::Helpless {
        continue;
      }

      if let Some(hit) = attack.find_hit(time, &order, gait, damage_types) {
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

  /// Marks the last leap under `order` as over, without changing a row that has none in progress.
  fn end_jump(order: &mut RowMut<'_, AttackOrder>) {
    if order.jump.is_some_and(|jump| !jump.is_over)
      && let Some(jump) = &mut order.jump
    {
      jump.is_over = true;
    }
  }

  /// Returns the body attack of `attacker` under `order`, or `None` when its entity has none.
  fn find_monster_attack<'a>(
    definitions: &'a BTreeMap<EntityName, Arc<CreatureAttackDefinition>>,
    objects: &ObjectRegistry,
    attacker: ObjectId,
    order: &AttackOrder,
  ) -> Option<MonsterAttack<'a>> {
    Some(MonsterAttack::new(
      definitions.get(&objects.get_records().get(attacker)?.entity)?,
      attacker,
      objects.get_place(attacker)?,
      order.target,
      objects.get_records().get(order.target)?.position,
    ))
  }

  /// Returns the firearm in the hands of `holder`, if any.
  fn find_drawn_firearm(objects: &ObjectRegistry, inventory: Inventory<'_>, holder: ObjectId) -> Option<ObjectId> {
    inventory
      .get_active_item(objects, holder)
      .filter(|item| Self::is_firearm(objects, inventory, *item))
  }

  fn is_firearm(objects: &ObjectRegistry, inventory: Inventory<'_>, item: ObjectId) -> bool {
    inventory
      .find_definition(objects, item)
      .is_some_and(|definition| definition.r#type == ItemType::Firearm)
  }

  /// Returns the firearm that `attacker` takes in hand: the most expensive of those it can, the first of equals, or
  /// `None` with a firearm in hand already (`CAI_Stalker::update_best_item_info`).
  fn find_firearm_to_equip(objects: &ObjectRegistry, inventory: Inventory<'_>, attacker: ObjectId) -> Option<ObjectId> {
    if Self::find_drawn_firearm(objects, inventory, attacker).is_some() {
      return None;
    }

    inventory
      .iter_held(objects, attacker)
      .filter(|item| {
        Self::is_firearm(objects, inventory, *item) && inventory.find_drawn_slot(objects, attacker, *item).is_ok()
      })
      .min_by_key(|item| {
        Reverse(
          inventory
            .find_definition(objects, *item)
            .map_or(0, |definition| definition.cost),
        )
      })
  }

  /// Returns the command `attacker` gives the firearm in its hands at the tick of `time`, if any; `None` without one.
  fn find_weapon_command(
    time: &LoopTime,
    order: &AttackOrder,
    objects: &ObjectRegistry,
    inventory: Inventory<'_>,
    attacker: ObjectId,
  ) -> Option<WeaponCommand> {
    let firearm: ObjectId = Self::find_drawn_firearm(objects, inventory, attacker)?;

    match time.tick.saturating_sub(order.since) % AttackOrder::PERIOD {
      0 if Self::is_empty(objects, firearm) => Some(WeaponCommand::Reload),
      0 => Some(WeaponCommand::Fire { is_down: true }),
      1 => Some(WeaponCommand::Fire { is_down: false }),
      _ => None,
    }
  }

  /// Releases the trigger of `attacker` at `tick`. Every end of an order must call it.
  ///
  /// An order may end between a press and its release, and an automatic weapon fires while its trigger is held.
  pub fn release_trigger(attacker: ObjectId, requests: &mut Store<CreatureRequests, Online>, tick: u64) {
    requests
      .get_mut_or_default(attacker, tick)
      .weapon
      .push(WeaponCommand::Fire { is_down: false });
  }

  /// Returns whether `firearm` has no round loaded.
  fn is_empty(objects: &ObjectRegistry, firearm: ObjectId) -> bool {
    objects
      .get_weapons()
      .get(firearm)
      .is_some_and(|weapon| weapon.rounds == 0)
  }

  /// Returns the aim of `attacker` under `order`, from its eye at its target's chest, or `None` when either is dead or
  /// has no record.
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
