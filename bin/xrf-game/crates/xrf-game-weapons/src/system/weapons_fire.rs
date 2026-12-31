use std::borrow::Cow;

use xrf_game_contract::{ProjectileLaunch, Shot};
use xrf_game_objects::{EntityName, ObjectItem, ObjectWeapon};

use crate::attribute::weapon_attribute::WeaponAttribute;
use crate::config::weapon_ballistics::WeaponBallistics;
use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::weapon_launch::WeaponLaunch;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hooks::weapon_hooks::WeaponMisfireModifier;
use crate::state::weapon_attack::WeaponAttack;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Fires the rounds that are due and stops the pull when nothing is left to fire (`CWeaponMagazined::state_Fire`).
  ///
  /// A round fires while rounds are left, the shot timer has run out, the trigger is held or the first shot is still
  /// due, and the mode allows more shots. `misfire` modifies the misfire chance of each shot.
  pub(crate) fn update_fire(
    &mut self,
    hand: &mut WeaponHand,
    delta: f32,
    misfire: &WeaponMisfireModifier,
    context: &mut HolderContext<'_>,
  ) {
    let Some(config) = self.find_config(hand, context) else {
      return;
    };
    let queue: i8 = self.get_queue_size(hand, config);

    while Self::get_rounds(context.objects, hand) > 0
      && hand.shot_timer < 0.0
      && (hand.is_working || hand.is_single_shot)
      && (queue < 0 || i64::from(hand.shots) < i64::from(queue))
    {
      hand.is_single_shot = false;
      hand.shot_timer = config.get_shot_time(queue, hand.shots);
      hand.shots += 1;

      if self.fire_round(hand, config, misfire, context) {
        self.stop_shooting(hand, config, context);

        return;
      }
    }

    if hand.shot_timer < 0.0 {
      if Self::get_rounds(context.objects, hand) == 0 {
        self.on_magazine_empty(hand, context);
      }

      self.stop_shooting(hand, config, context);
    } else {
      hand.shot_timer -= delta;
    }
  }

  /// Stops the pull and tells the recoil (`StopShooting`, `FireEnd`). The weapon leaves the shots at once unless the
  /// motion of the last one plays out first.
  fn stop_shooting(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    if hand.motion.is_none() || !self.is_full_shot_motion(config) {
      self.end_shots(hand, config, context);
    }

    hand.is_working = false;

    if let Some(recoil) = &mut self.recoil {
      recoil.stop_shooting();
    }
  }

  /// Idles the weapon after its shots, or reloads an empty one that does so by itself
  /// (`CWeaponMagazinedWGrenade::OnAnimationEnd`).
  pub(crate) fn end_shots(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    if config.is_reload_automatic && Self::get_rounds(context.objects, hand) == 0 {
      self.reload(hand, config, context);
    } else {
      self.switch_state(hand, WeaponState::Idle, context);
    }
  }

  /// Fires one round and returns whether it jammed the weapon (`CheckForMisfire`, `OnShot`, `FireTrace`).
  ///
  /// The misfire is drawn against the chance from the `misfire` hook, for the weapon's own attack alone. The shot
  /// spends the round, wears the weapon, or the attachment that fired it, by the attack's wear times the round's, and
  /// emits its sound, motion, recoil and bullets, or its projectile. A jammed shot leaves too.
  fn fire_round(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    misfire: &WeaponMisfireModifier,
    context: &mut HolderContext<'_>,
  ) -> bool {
    let condition: f32 = context
      .objects
      .get_items()
      .get(hand.get_source())
      .map_or(ObjectItem::NEW_CONDITION, |item| item.condition);
    let chance: f32 = misfire(context.objects, hand.item, config.misfire.get_probability(condition)).clamp(0.0, 1.0);
    let is_misfired: bool = hand.attack == WeaponAttack::Primary
      && self
        .next_stream(Self::MISFIRE_DOMAIN, hand.item, context.random)
        .next_f32()
        < chance;

    if is_misfired {
      self.get_item_or_new(hand.item, config).is_misfired = true;
      hand.is_working = false;
    }

    let rounds: u16 = Self::get_rounds(context.objects, hand).saturating_sub(1);

    let is_suppressed: bool =
      Self::is_suppressed(self.get_configs(), config, context.objects, &context.list_acting(hand));

    self.emit(
      hand,
      WeaponEventKind::Shot {
        is_first: hand.shots == 1,
        is_misfired,
        is_suppressed,
        rounds,
      },
      context,
    );
    self.play_shot(hand, config, context);

    let Some(mut row): Option<ObjectWeapon> = context.objects.get_magazine(hand.get_magazine()).copied() else {
      return is_misfired;
    };
    let configs: &WeaponConfigs = self.share_configs();
    let Some(entity) = config.get_loaded_ammo(row.ammo_type) else {
      return is_misfired;
    };
    let ammo: Cow<'_, AmmoDefinition> = configs.get_ammo(entity);

    // X-Ray plays `CWeaponShotEffector` only on the actor's camera, so a holder without a view has no recoil.
    if context.view.is_some() {
      self.kick(hand, config, &ammo, context);
    }

    let worn: f32 = (condition - config.get_wear(hand.shots) * ammo.wear_factor).clamp(0.0, 1.0);

    row.rounds = row.rounds.saturating_sub(1);
    context.objects.set_magazine(hand.get_magazine(), row);
    context
      .objects
      .set_item(hand.get_source(), ObjectItem { condition: worn });

    // A jammed shot still leaves: `FireTrace` runs before the jam stops the weapon.
    match (&ammo.projectile, &config.launch) {
      (Some(projectile), Some(launch)) => {
        Self::launch(hand, launch, EntityName::new(projectile.get_name()), context);
      }
      // The definitions refuse a weapon that takes such a round and launches nothing.
      (Some(_), None) => {}
      (None, _) => self.fire_trace(hand, config, entity, &ammo, worn, context),
    }

    is_misfired
  }

  /// Launches `projectile` from the holder's eye along its aim, whatever the dispersion, as X-Ray's launchers do.
  fn launch(hand: &WeaponHand, launch: &WeaponLaunch, projectile: EntityName, context: &mut HolderContext<'_>) {
    context.launches.push(ProjectileLaunch {
      shooter: context.holder,
      weapon: Some(hand.item),
      projectile,
      aim: context.shooter.aim,
      speed: launch.speed,
      is_drop_compensated: launch.is_drop_compensated && hand.is_aiming,
    });
  }

  /// Fires the bullets of a round from the holder's eye along its aim (`FireTrace` and part of `FireBullet`).
  ///
  /// The dispersion is that of the weapon at `condition`, already worn by this shot, plus the holder's share and not
  /// the crosshair's eased value (`GetFireDispersion`). The factors of the round scale the weapon's speed, impulse,
  /// range and hit power as its modifiers leave them, the last also multiplied by what the holder deals. The weapon's
  /// factor scales the round's piercing.
  fn fire_trace(
    &self,
    hand: &WeaponHand,
    config: &WeaponConfig,
    entity: &EntityName,
    ammo: &AmmoDefinition,
    condition: f32,
    context: &mut HolderContext<'_>,
  ) {
    let ballistics: &WeaponBallistics = &config.ballistics;
    let [dispersion, speed, power, impulse]: [f32; 4] = context.get_modifiers(hand).get_current(
      [
        WeaponAttribute::Dispersion,
        WeaponAttribute::BulletSpeed,
        WeaponAttribute::HitPower,
        WeaponAttribute::Impulse,
      ],
      config,
      hand.is_aiming,
    );

    context.shots.push(Shot {
      weapon: hand.item,
      shooter: context.holder,
      ammo: entity.clone(),
      aim: context.shooter.aim,
      dispersion: Self::get_weapon_dispersion(dispersion, ballistics, ammo, condition) + self.dispersion.holder,
      speed: speed * ammo.speed_factor,
      power: power * ammo.hit_factor * self.damage_dealt,
      impulse: impulse * ammo.impulse_factor,
      range: ballistics.fire_distance * ammo.distance_factor,
      armor_piercing: ammo.armor_piercing * ballistics.armor_piercing_factor,
      hit_probability: ballistics.hit_probability,
      pellets: ammo.pellets,
      is_ricochet_allowed: ammo.is_ricochet_allowed,
    });
  }
}
