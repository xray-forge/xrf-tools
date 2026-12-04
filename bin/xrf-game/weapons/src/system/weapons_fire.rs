use std::sync::Arc;

use xrf_game_objects::{ObjectItem, ObjectWeapon};

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hooks::weapon_hooks::WeaponHooks;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_state::WeaponState;
use crate::system::weapons::Weapons;
use crate::system::weapons_context::WeaponsContext;

impl Weapons {
  /// `CWeaponMagazined::state_Fire`: while rounds are left, the timer has run out, the trigger is held or the pull's
  /// first shot is owed, and the queue is not full, fires a round and waits the mode's time; once the timer runs out
  /// with nothing to fire, the pull stops.
  pub(crate) fn update_fire(&mut self, hand: &mut WeaponHand, delta: f32, context: &mut WeaponsContext<'_>) {
    let configs: Arc<WeaponConfigs> = self.share_configs();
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

      if self.fire_round(hand, (config, context)) {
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

  /// `StopShooting`: the trigger let go, and the weapon idles at once unless a shot's motion plays out first.
  fn stop_shooting(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut WeaponsContext<'_>)) {
    if hand.motion.is_none() || !self.is_full_shot_motion(config) {
      self.switch_state(hand, WeaponState::Idle, context);
    }

    hand.is_working = false;
  }

  /// One shot, `CheckForMisfire`, `OnShot` and `FireTrace`: the misfire drawn against the condition's chance as the
  /// hook leaves it, the shot's sound and motion, then the round spent and the weapon worn by the shot's wear times the
  /// round's `impair`. Answers whether the shot jammed the weapon.
  fn fire_round(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut WeaponsContext<'_>)) -> bool {
    let condition: f32 = context
      .objects
      .get_items()
      .get(hand.item)
      .map_or(ObjectItem::NEW_CONDITION, |item| item.condition);
    let chance: f32 = context.hooks.get(&WeaponHooks::MISFIRE).map_or(0.0, |modify| {
      modify(context.objects, hand.item, config.misfire.get_probability(condition)).clamp(0.0, 1.0)
    });
    let is_misfired: bool = self.draw_unit() < chance;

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
    let impair: f32 = config
      .ammo_classes
      .get(usize::from(row.ammo_type))
      .map_or(1.0, |section| self.get_configs().get_impair(section));

    row.rounds = row.rounds.saturating_sub(1);
    context.objects.set_weapon(hand.item, row);
    context.objects.set_item(
      hand.item,
      ObjectItem {
        condition: (condition - config.get_wear(hand.shots) * impair).clamp(0.0, 1.0),
      },
    );

    is_misfired
  }
}
