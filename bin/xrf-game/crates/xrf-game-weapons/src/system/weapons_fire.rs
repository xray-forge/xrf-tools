use std::borrow::Cow;

use xrf_game_contract::Shot;
use xrf_game_objects::{ObjectItem, ObjectWeapon};

use crate::config::ammo_config::AmmoConfig;
use crate::config::weapon_ballistics::WeaponBallistics;
use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hooks::weapon_hooks::WeaponMisfireModifier;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// `CWeaponMagazined::state_Fire`: while rounds are left, the timer has run out, the trigger is held or the pull's
  /// first shot is owed, and the queue is not full, fires a round and waits the mode's time; once the timer runs out
  /// with nothing to fire, the pull stops. Each shot's misfire chance is as `misfire` leaves it.
  pub(crate) fn update_fire(
    &mut self,
    hand: &mut WeaponHand,
    (delta, misfire): (f32, &WeaponMisfireModifier),
    context: &mut HolderContext<'_>,
  ) {
    let configs: &WeaponConfigs = self.share_configs();
    let Some(config) = configs.get(&hand.section) else {
      return;
    };
    let queue: i8 = config.get_queue_size(self.get_item_or_new((hand.item, config)).fire_mode);

    while Self::get_rounds(context.objects, hand.item) > 0
      && hand.shot_timer < 0.0
      && (hand.is_working || hand.is_single_shot)
      && (queue < 0 || i64::from(hand.shots) < i64::from(queue))
    {
      hand.is_single_shot = false;
      hand.shot_timer = config.get_shot_time(queue, hand.shots);
      hand.shots += 1;

      if self.fire_round(hand, (config, misfire), context) {
        self.stop_shooting(hand, (config, context));

        return;
      }
    }

    if hand.shot_timer < 0.0 {
      if Self::get_rounds(context.objects, hand.item) == 0 {
        self.on_magazine_empty(hand, context);
      }

      self.stop_shooting(hand, (config, context));
    } else {
      hand.shot_timer -= delta;
    }
  }

  /// `StopShooting`: the trigger let go, and the weapon idles at once unless a shot's motion plays out first;
  /// `FireEnd` tells the recoil its pull stopped.
  fn stop_shooting(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut HolderContext<'_>)) {
    if hand.motion.is_none() || !self.is_full_shot_motion(config) {
      self.switch_state(hand, WeaponState::Idle, context);
    }

    hand.is_working = false;

    if let Some(recoil) = &mut self.recoil {
      recoil.stop_shooting();
    }
  }

  /// One shot, `CheckForMisfire`, `OnShot` and `FireTrace`: the misfire drawn against the condition's chance as the
  /// `misfire` hook leaves it, the shot's sound, motion and recoil, then the round spent, the weapon worn by the shot's
  /// wear times the round's `impair`, and the round's bullets handed on, a jammed shot's too. Answers whether the shot
  /// jammed the weapon.
  fn fire_round(
    &mut self,
    hand: &mut WeaponHand,
    (config, misfire): (&WeaponConfig, &WeaponMisfireModifier),
    context: &mut HolderContext<'_>,
  ) -> bool {
    let condition: f32 = context
      .objects
      .get_items()
      .get(hand.item)
      .map_or(ObjectItem::NEW_CONDITION, |item| item.condition);
    let chance: f32 = misfire(context.objects, hand.item, config.misfire.get_probability(condition)).clamp(0.0, 1.0);
    let is_misfired: bool = self
      .next_stream(Self::MISFIRE_DOMAIN, hand.item, context.random)
      .next_f32()
      < chance;

    if is_misfired {
      self.get_item_or_new((hand.item, config)).is_misfired = true;
      hand.is_working = false;
    }

    self.emit(
      hand,
      WeaponEventKind::Shot {
        is_first: hand.shots == 1,
        is_misfired,
      },
      context,
    );
    self.play_shot(hand, (config, context));

    let Some(mut row): Option<ObjectWeapon> = context.objects.get_weapons().get(hand.item).copied() else {
      return is_misfired;
    };
    let configs: &WeaponConfigs = self.share_configs();
    let section: &str = config
      .ammo_classes
      .get(usize::from(row.ammo_type))
      .map_or("", String::as_str);
    let ammo: Cow<'_, AmmoConfig> = configs.get_ammo(section);

    // Only a holder with a view of its own kicks, as only the actor's camera carries `CWeaponShotEffector`.
    if context.view.is_some() {
      self.kick(hand, (config, &ammo), context.random);
    }

    let worn: f32 = (condition - config.get_wear(hand.shots) * ammo.impair).clamp(0.0, 1.0);

    row.rounds = row.rounds.saturating_sub(1);
    context.objects.set_weapon(hand.item, row);
    context.objects.set_item(hand.item, ObjectItem { condition: worn });

    // A jammed shot still leaves: `FireTrace` runs before the jam stops the weapon.
    self.fire_trace(hand, (config, (section, &ammo)), (worn, context));

    is_misfired
  }

  /// `FireTrace` and `FireBullet`'s share of a shot: the round's bullets leave the holder's eye along its aim with the
  /// dispersion of the weapon worn to
  /// `condition` by this shot plus the holder's share, not the crosshair's eased one, as `GetFireDispersion` gives it;
  /// the weapon's speed, hit power at the holder's difficulty, impulse and range by the round's factors, the
  /// round's piercing by the weapon's, and the weapon's chance to hit the player.
  fn fire_trace(
    &self,
    hand: &WeaponHand,
    (config, (section, ammo)): (&WeaponConfig, (&str, &AmmoConfig)),
    (condition, context): (f32, &mut HolderContext<'_>),
  ) {
    let ballistics: &WeaponBallistics = &config.ballistics;

    context.shots.push(Shot {
      weapon: hand.item,
      shooter: context.holder,
      ammo: String::from(section),
      aim: context.shooter.aim,
      dispersion: Self::get_weapon_dispersion(ballistics, (ammo, condition)) + self.dispersion.holder,
      speed: ballistics.bullet_speed * ammo.speed_factor,
      power: ballistics.get_hit_power(self.difficulty) * ammo.hit_factor,
      impulse: ballistics.hit_impulse * ammo.impulse_factor,
      range: ballistics.fire_distance * ammo.distance_factor,
      armor_piercing: ammo.armor_piercing * ballistics.armor_piercing_factor,
      hit_probability: ballistics.hit_probability,
      pellets: ammo.pellets,
      is_ricochet_allowed: ammo.is_ricochet_allowed,
    });
  }
}
