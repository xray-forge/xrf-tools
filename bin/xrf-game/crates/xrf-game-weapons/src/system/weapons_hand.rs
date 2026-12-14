use xrf_game_contract::WeaponCommand;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::RowMut;

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::config::weapon_kind::WeaponKind;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hooks::weapon_hooks::WeaponMisfireModifier;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_item::WeaponItem;
use crate::state::weapon_reload_stage::WeaponReloadStage;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Matches the drawn weapon to the holder's hand: a weapon no longer in hand hides first, as `CInventory::Activate`
  /// waits for the old item's hide, and one the holder no longer holds goes at once; then the firearm in hand shows.
  pub(crate) fn sync_hand(&mut self, context: &mut HolderContext<'_>) {
    let target: Option<ObjectId> = context
      .inventory
      .get()
      .get_active_item(context.objects, context.holder)
      .filter(|item| self.is_firearm(context.objects, *item));

    if let Some(mut hand) = self.hand.take() {
      if Some(hand.item) == target {
        self.hand = Some(hand);

        return;
      }

      if context.objects.get_parent(hand.item) == Some(context.holder) {
        if hand.state != WeaponState::Hiding {
          self.switch_state(&mut hand, WeaponState::Hiding, context);
        }

        self.hand = Some(hand);

        return;
      }
    }

    if let Some(item) = target
      && let Some(section) = context
        .objects
        .get_records()
        .get(item)
        .map(|record| record.section.clone())
    {
      let mut hand: WeaponHand = WeaponHand::new(item, section);

      self.switch_state(&mut hand, WeaponState::Showing, context);
      self.hand = Some(hand);
    }
  }

  /// Moves the drawn weapon's motion and queue on by `delta` seconds, `CHudItem::UpdateCL` then
  /// `CWeaponMagazined::UpdateCL`, a shot's misfire chance as `misfire` leaves it; a weapon whose hide ended goes and
  /// the next shows.
  pub(crate) fn update(&mut self, (delta, misfire): (f32, &WeaponMisfireModifier), context: &mut HolderContext<'_>) {
    let Some(mut hand) = self.hand.take() else {
      return;
    };

    if !self.update_motion(&mut hand, context) {
      self.sync_hand(context);

      return;
    }

    match hand.state {
      WeaponState::Fire => self.update_fire(&mut hand, (delta, misfire), context),
      WeaponState::Showing | WeaponState::Hiding | WeaponState::Reload | WeaponState::Idle => {
        hand.shot_timer = (hand.shot_timer - delta).max(0.0);
      }
      WeaponState::SwitchMode | WeaponState::AimStart | WeaponState::AimEnd => {}
    }

    self.hand = Some(hand);
  }

  /// Takes one command for the drawn weapon; none drawn ignores it.
  pub(crate) fn act(&mut self, command: WeaponCommand, context: &mut HolderContext<'_>) {
    let Some(mut hand) = self.hand.take() else {
      return;
    };

    self.act_on(&mut hand, command, context);
    self.hand = Some(hand);
  }

  /// Whether `item` is a firearm modelled here with its registry row.
  fn is_firearm(&self, objects: &ObjectRegistry, item: ObjectId) -> bool {
    objects.get_weapons().get(item).is_some()
      && objects
        .get_records()
        .get(item)
        .is_some_and(|record| self.get_configs().get(&record.section).is_some())
  }

  /// Passes the motion's reload mark and its end: a mark reloads once, an end reports to the state it was played as.
  /// Answers whether the weapon stays drawn.
  fn update_motion(&mut self, hand: &mut WeaponHand, context: &mut HolderContext<'_>) -> bool {
    let now: u64 = self.now;
    let Some(motion) = hand.motion.as_mut() else {
      return true;
    };

    if motion.mark.is_some_and(|mark| now >= mark) {
      motion.mark = None;

      if motion.state == WeaponState::Reload {
        self.on_reload_mark(hand, context);
      }
    }

    let Some(motion) = hand.motion.as_ref() else {
      return true;
    };

    if motion.end.is_some_and(|end| now > end) {
      let state: WeaponState = motion.state;

      hand.motion = None;

      return self.on_motion_end(hand, state, context);
    }

    true
  }

  /// `OnAnimationEnd` of the classes: what a motion ended as moves the weapon on. Answers whether it stays drawn.
  fn on_motion_end(&mut self, hand: &mut WeaponHand, state: WeaponState, context: &mut HolderContext<'_>) -> bool {
    let configs: &WeaponConfigs = self.share_configs();
    let Some(config) = configs.get(&hand.section) else {
      return false;
    };

    if state == WeaponState::Reload && config.is_tri_state_reload {
      self.on_tri_state_end(hand, (config, context));

      return true;
    }

    match state {
      WeaponState::Reload => {
        if hand.needs_reload {
          self.reload_magazine(hand, (config, context));
        }

        self.switch_state(hand, WeaponState::Idle, context);
      }
      WeaponState::Hiding => {
        hand.is_working = false;

        return false;
      }
      WeaponState::Showing | WeaponState::AimStart | WeaponState::AimEnd => {
        self.switch_state(hand, WeaponState::Idle, context);
      }
      WeaponState::Idle => self.enter_idle(hand, (config, context)),
      WeaponState::Fire => {
        if !hand.is_working || Self::get_rounds(context.objects, hand.item) == 0 {
          self.switch_state(hand, WeaponState::Idle, context);
        }
      }
      WeaponState::SwitchMode => {
        self.turn_fire_mode(hand, config);
        self.switch_state(hand, WeaponState::Idle, context);
      }
    }

    true
  }

  /// `OnStateSwitch`: enters `state` and plays what it starts with. A shotgun loading shell by shell enters its stage.
  pub(crate) fn switch_state(&mut self, hand: &mut WeaponHand, state: WeaponState, context: &mut HolderContext<'_>) {
    let configs: &WeaponConfigs = self.share_configs();
    let Some(config) = configs.get(&hand.section) else {
      return;
    };
    let previous: WeaponState = hand.state;

    hand.state = state;

    match state {
      WeaponState::Idle => self.enter_idle(hand, (config, context)),
      WeaponState::Fire => {
        hand.is_single_shot = true;
        hand.shots = 0;

        // A shotgun fires one round a pull (`CWeaponShotgun::switch2_Fire`).
        if config.kind != WeaponKind::Magazined {
          hand.is_working = false;
        }
      }
      WeaponState::Reload if config.is_tri_state_reload => self.enter_tri_state(hand, (config, context)),
      WeaponState::Reload => self.enter_reload(hand, (config, context)),
      WeaponState::Showing => {
        self.emit(hand, WeaponEventKind::Show, context);
        hand.is_pending = true;
        self.play_show(hand, (config, context));
      }
      WeaponState::Hiding if previous != WeaponState::Hiding => {
        // `on_weapon_hide`: the recoil stops where it stands.
        self.recoil = None;
        self.zoom_out(hand, (config, context));
        hand.is_working = false;
        self.emit(hand, WeaponEventKind::Hide, context);
        self.play_hide(hand, (config, context));
        hand.is_pending = true;
      }
      WeaponState::Hiding | WeaponState::SwitchMode => {}
      WeaponState::AimStart | WeaponState::AimEnd => self.play_aim_edge(hand, (config, context)),
    }
  }

  /// `switch2_Idle`: the pull's count reset, free to act, the idle playing.
  fn enter_idle(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut HolderContext<'_>)) {
    hand.shots = 0;
    hand.is_pending = false;
    self.play_idle(hand, (config, context));
  }

  /// `switch2_Reload`: the trigger let go, the magazine owed its fill, the reload sound and motion.
  fn enter_reload(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut HolderContext<'_>)) {
    let rounds: u16 = Self::get_rounds(context.objects, hand.item);
    let is_misfired: bool = self.is_misfired(hand.item);

    hand.is_working = false;
    hand.needs_reload = true;
    self.emit(
      hand,
      WeaponEventKind::Reload {
        is_empty: rounds == 0,
        is_misfired: is_misfired && rounds > 0,
        is_single: config.kind == WeaponKind::DoubleBarrel && rounds == 1,
      },
      context,
    );
    self.play_reload(hand, (config, context));
    hand.is_pending = true;
  }

  /// `CWeaponShotgun::OnStateSwitch` for a reload: a full tube or no cartridge closes at once, else the stage plays.
  fn enter_tri_state(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut HolderContext<'_>)) {
    let rounds: u16 = Self::get_rounds(context.objects, hand.item);

    if rounds >= config.magazine_size || !self.has_cartridges(hand, (config, context), 1) {
      self.close_action(hand, (config, context));
      hand.reload_stage = WeaponReloadStage::Close;

      return;
    }

    match hand.reload_stage {
      WeaponReloadStage::Open => {
        hand.was_empty = rounds == 0;
        self.emit(hand, WeaponEventKind::Open, context);
        self.play(hand, ("anm_open", WeaponState::Reload), (config, context));
        hand.is_pending = true;
      }
      WeaponReloadStage::AddCartridge => {
        self.emit(hand, WeaponEventKind::AddCartridge, context);
        self.play(hand, ("anm_add_cartridge", WeaponState::Reload), (config, context));
        hand.is_pending = true;
      }
      WeaponReloadStage::Close | WeaponReloadStage::CloseEmpty => self.close_action(hand, (config, context)),
    }
  }

  /// `switch2_EndReload`: free again, the close sound and motion, the empty one where the reload began empty.
  fn close_action(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut HolderContext<'_>)) {
    let alias: &str = if hand.was_empty && self.has_motion(config, "anm_close_empty") {
      "anm_close_empty"
    } else {
      "anm_close"
    };

    hand.is_pending = false;
    self.emit(
      hand,
      WeaponEventKind::Close {
        is_empty: hand.was_empty,
      },
      context,
    );
    self.play(hand, (alias, WeaponState::Reload), (config, context));
  }

  /// `CWeaponShotgun::OnAnimationEnd` for a reload: open leads to adding, each added cartridge to the next until none
  /// goes in, and the close to idle.
  fn on_tri_state_end(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut HolderContext<'_>)) {
    match hand.reload_stage {
      WeaponReloadStage::Open => {
        hand.reload_stage = WeaponReloadStage::AddCartridge;
        self.switch_state(hand, WeaponState::Reload, context);
      }
      WeaponReloadStage::AddCartridge => {
        if !self.add_cartridge(hand, (config, context)) {
          hand.reload_stage = WeaponReloadStage::Close;
        } else if hand.was_empty && config.is_empty_close {
          hand.reload_stage = WeaponReloadStage::CloseEmpty;
        }

        self.switch_state(hand, WeaponState::Reload, context);
      }
      WeaponReloadStage::Close => {
        hand.was_empty = false;
        hand.reload_stage = WeaponReloadStage::Open;
        self.switch_state(hand, WeaponState::Idle, context);
      }
      WeaponReloadStage::CloseEmpty => {
        hand.reload_stage = WeaponReloadStage::Open;
        self.switch_state(hand, WeaponState::Reload, context);
      }
    }
  }

  /// `UpdateFireMode`: turns the mode forward or back around the list.
  pub(crate) fn turn_fire_mode(&mut self, hand: &WeaponHand, config: &WeaponConfig) {
    let count: usize = config.fire_modes.len();

    if count == 0 {
      return;
    }

    let mut item: RowMut<'_, WeaponItem> = self.get_item_or_new((hand.item, config));
    let step: usize = if hand.is_next_mode { 1 } else { count - 1 };

    item.fire_mode = u8::try_from((usize::from(item.fire_mode) + step) % count).unwrap_or(0);
  }
}
