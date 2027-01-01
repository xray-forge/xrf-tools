use std::borrow::Cow;

use xrf_game_contract::{ProjectileLaunch, Shot};
use xrf_game_objects::{EntityName, ObjectItem, ObjectWeapon};

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::weapon_launch::WeaponLaunch;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hooks::weapon_hooks::WeaponMisfireModifier;
use crate::shot::shot_setup::ShotSetup;
use crate::shot::shot_values::ShotValues;
use crate::state::weapon_attack::WeaponAttack;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Fires the rounds that are due and stops the pull when nothing is left to fire (`CWeaponMagazined::state_Fire`).
  ///
  /// A round fires while rounds are left, the shot timer has run out, the trigger is held or the first shot is still
  /// due, and the mode allows more shots. A shot of a pull counts from when the one before was due, not from the tick
  /// it left at, so the pull keeps its rate. `misfire` modifies the misfire chance of each shot.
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

      let overdue: f32 = if hand.shots == 0 { 0.0 } else { hand.shot_timer };

      hand.shot_timer = overdue + config.get_shot_time(queue, hand.shots);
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
  /// motion of the last one plays out first, which one that loops never does.
  fn stop_shooting(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let is_shot_playing: bool = hand
      .motion
      .as_ref()
      .is_some_and(|motion| motion.state == WeaponState::Fire && motion.end.is_some());

    if !is_shot_playing || !self.is_full_shot_motion(config) {
      self.end_shots(hand, config, context);
    }

    hand.is_working = false;

    if let Some(recoil) = &mut self.row.recoil {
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
  /// The shot emits its sound, motion and recoil, spends the round, wears the weapon, or the attachment that fired it,
  /// by the attack's wear times the round's, and delivers the round. A jammed shot leaves too, as `FireTrace` runs
  /// before the jam stops the weapon.
  fn fire_round(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    misfire: &WeaponMisfireModifier,
    context: &mut HolderContext<'_>,
  ) -> bool {
    let condition: f32 = context.get_condition(hand);
    let is_misfired: bool = self.jam(hand, config, misfire, context);

    self.emit_shot(hand, config, is_misfired, context);
    self.play_shot(hand, config, context);

    let Some(mut magazine): Option<ObjectWeapon> = context.objects.get_magazine(hand.get_magazine()).copied() else {
      return is_misfired;
    };
    let Some(entity) = config.get_loaded_ammo(magazine.ammo_type) else {
      return is_misfired;
    };
    let configs: &WeaponConfigs = self.share_configs();
    let ammo: Cow<'_, AmmoDefinition> = configs.get_ammo(entity);

    let worn: f32 = config.get_worn_condition(condition, hand.shots, &ammo);
    // The shot is weighed as the weapon is after it (`GetFireDispersion` runs once the condition has fallen).
    let values: ShotValues = ShotValues::weigh(
      &context.get_modifiers(hand),
      config,
      &ammo,
      &ShotSetup {
        condition: worn,
        holder_dispersion: self.row.dispersion.holder,
        damage_dealt: self.damage_dealt,
        is_aiming: hand.is_aiming,
      },
    );

    // X-Ray plays `CWeaponShotEffector` only on the actor's camera, so a holder without a view has no recoil.
    if context.view.is_some() {
      self.kick(hand, config, &values, context);
    }

    magazine.rounds = magazine.rounds.saturating_sub(1);
    context.objects.set_magazine(hand.get_magazine(), magazine);
    context
      .objects
      .set_item(hand.get_source(), ObjectItem { condition: worn });

    match (&ammo.projectile, &config.launch) {
      (Some(projectile), Some(launch)) => {
        Self::launch(hand, launch, EntityName::new(projectile.get_name()), context);
      }
      // The definitions refuse a weapon that takes such a round and launches nothing.
      (Some(_), None) => {}
      (None, _) => Self::fire_trace(hand, config, entity, &ammo, &values, context),
    }

    is_misfired
  }

  /// Draws whether the shot jams the weapon in `hand`, by the chance of its condition as `misfire` modifies it, and
  /// returns whether it did (`CheckForMisfire`). Only the weapon's own attack jams. A jam lets go of the trigger.
  fn jam(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    misfire: &WeaponMisfireModifier,
    context: &mut HolderContext<'_>,
  ) -> bool {
    if hand.attack != WeaponAttack::Primary {
      return false;
    }

    let chance: f32 = misfire(
      context.objects,
      hand.item,
      config.misfire.get_probability(context.get_condition(hand)),
    );
    let is_misfired: bool = self
      .next_stream(Self::MISFIRE_DOMAIN, hand.item, context.random)
      .next_f32()
      < chance.clamp(0.0, 1.0);

    if is_misfired {
      self.get_item_or_new(hand.item, config).is_misfired = true;
      hand.is_working = false;
    }

    is_misfired
  }

  /// Tells of the shot that the weapon in `hand` fires now, with the rounds it leaves.
  fn emit_shot(&self, hand: &WeaponHand, config: &WeaponConfig, is_misfired: bool, context: &mut HolderContext<'_>) {
    let kind: WeaponEventKind = WeaponEventKind::Shot {
      is_first: hand.shots == 1,
      is_misfired,
      is_suppressed: Self::is_suppressed(self.get_configs(), config, context.objects, &context.list_acting(hand)),
      rounds: Self::get_rounds(context.objects, hand).saturating_sub(1),
    };

    self.emit(hand, kind, context);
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

  /// Fires the bullets of a round from the holder's eye along its aim (`FireTrace` and part of `FireBullet`), as
  /// `values` weigh them.
  ///
  /// The dispersion has the holder's own share and not the crosshair's eased value (`GetFireDispersion`).
  fn fire_trace(
    hand: &WeaponHand,
    config: &WeaponConfig,
    entity: &EntityName,
    ammo: &AmmoDefinition,
    values: &ShotValues,
    context: &mut HolderContext<'_>,
  ) {
    context.shots.push(Shot {
      weapon: hand.item,
      shooter: context.holder,
      ammo: entity.clone(),
      aim: context.shooter.aim,
      dispersion: values.dispersion.current,
      speed: values.speed.current,
      power: values.power.current,
      impulse: values.impulse.current,
      range: values.range.current,
      armor_piercing: values.armor_piercing.current,
      hit_probability: config.ballistics.hit_probability,
      pellets: ammo.pellets,
      is_ricochet_allowed: ammo.is_ricochet_allowed,
    });
  }
}
