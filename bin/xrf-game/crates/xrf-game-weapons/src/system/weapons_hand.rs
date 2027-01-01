use xrf_game_contract::WeaponCommand;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::RowMut;

use crate::config::weapon_config::WeaponConfig;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hooks::weapon_hooks::WeaponMisfireModifier;
use crate::hud::weapon_action::WeaponAction;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_item::WeaponItem;
use crate::state::weapon_reload_stage::WeaponReloadStage;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Matches the drawn weapon to the item in the holder's hand.
  ///
  /// A weapon no longer in hand hides first, as X-Ray's `CInventory::Activate` waits for the old item. A weapon the
  /// holder no longer holds itself, as one put into its bag, is removed at once. One that is being thrown is let go
  /// first. Then the weapon in hand is shown, in the attack it was last in.
  pub(crate) fn sync_hand(&mut self, context: &mut HolderContext<'_>) {
    let target: Option<ObjectId> = context
      .inventory
      .get_active_item(context.objects, context.holder)
      .filter(|item| self.is_weapon(context.objects, *item));

    if let Some(mut hand) = self.row.hand.take()
      && !self.drop_readied(&mut hand, context)
    {
      let is_held: bool = context.objects.get_parent(hand.item) == Some(context.holder);

      if hand.has_thrown() || (hand.state == WeaponState::Throw && is_held) {
        self.row.hand = Some(hand);

        return;
      }

      if Some(hand.item) == target {
        self.sync_attack(&mut hand, context);
        self.row.hand = Some(hand);

        return;
      }

      if is_held {
        if hand.state != WeaponState::Hiding {
          self.switch_state(&mut hand, WeaponState::Hiding, context);
        }

        self.row.hand = Some(hand);

        return;
      }
    }

    if let Some(item) = target
      && let Some(entity) = context
        .objects
        .get_records()
        .get(item)
        .map(|record| record.entity.clone())
    {
      let mut hand: WeaponHand = WeaponHand::new(item, entity);

      self.restore_attack(&mut hand, context);
      self.switch_state(&mut hand, WeaponState::Showing, context);
      self.row.hand = Some(hand);
    }
  }

  /// Moves the motion and the shots of the drawn weapon on by `delta` seconds (`CHudItem::UpdateCL`,
  /// `CWeaponMagazined::UpdateCL`). `misfire` modifies the misfire chance of each shot. Once a weapon is hidden, the
  /// next one is shown.
  pub(crate) fn update(&mut self, delta: f32, misfire: &WeaponMisfireModifier, context: &mut HolderContext<'_>) {
    let Some(mut hand) = self.row.hand.take() else {
      return;
    };

    if !self.update_motion(&mut hand, context) {
      self.sync_hand(context);

      return;
    }

    match hand.state {
      WeaponState::Fire => self.update_fire(&mut hand, delta, misfire, context),
      WeaponState::Showing | WeaponState::Hiding | WeaponState::Reload | WeaponState::Idle => {
        hand.shot_timer = (hand.shot_timer - delta).max(0.0);
      }
      WeaponState::ThrowHold => self.charge_throw(&mut hand, delta, context),
      WeaponState::SwitchMode
      | WeaponState::SwitchAttack
      | WeaponState::AimStart
      | WeaponState::AimEnd
      | WeaponState::ThrowStart
      | WeaponState::Throw
      | WeaponState::Strike
      | WeaponState::StrikeEnd => {}
    }

    self.row.hand = Some(hand);
  }

  /// Applies `command` to the drawn weapon. Without one it does nothing.
  pub(crate) fn act(&mut self, command: WeaponCommand, context: &mut HolderContext<'_>) {
    let Some(mut hand) = self.row.hand.take() else {
      return;
    };

    self.act_on(&mut hand, command, context);
    self.row.hand = Some(hand);
  }

  /// Returns whether `item` is a weapon, with a magazine in the registry where it loads rounds.
  fn is_weapon(&self, objects: &ObjectRegistry, item: ObjectId) -> bool {
    objects
      .get_entity(item)
      .and_then(|entity| self.get_configs().get(entity))
      .is_some_and(|config| !config.is_gun() || objects.get_weapons().get(item).is_some())
  }

  /// Handles the mark and the end of the current motion, and returns whether the weapon stays drawn. The mark reloads
  /// or throws once, or lands a strike. The end goes to the state the motion was played as. A state timed by its motion
  /// ends at once without one.
  fn update_motion(&mut self, hand: &mut WeaponHand, context: &mut HolderContext<'_>) -> bool {
    let now: u64 = self.now;
    let state: WeaponState = hand.state;
    let Some(motion) = hand.motion.as_mut() else {
      return !state.is_timed_by_motion() || self.on_motion_end(hand, state, context);
    };

    if motion.mark.is_some_and(|mark| now >= mark) {
      motion.mark = None;

      match motion.state {
        WeaponState::Reload => self.on_reload_mark(hand, context),
        WeaponState::Throw => self.release_throw(hand, context),
        WeaponState::Strike => self.land_strike(hand, context),
        _ => {}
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

  /// Moves the weapon on from a motion that ended as `state`, and returns whether it stays drawn (`OnAnimationEnd`).
  fn on_motion_end(&mut self, hand: &mut WeaponHand, state: WeaponState, context: &mut HolderContext<'_>) -> bool {
    let Some(config) = self.find_config(hand, context) else {
      return false;
    };

    if state == WeaponState::Reload && config.is_reload_by_round {
      self.on_round_reload_end(hand, config, context);

      return true;
    }

    match state {
      WeaponState::Reload => {
        if hand.needs_reload {
          self.reload_magazine(hand, config, context);
        }

        self.switch_state(hand, WeaponState::Idle, context);
      }
      WeaponState::Hiding => {
        hand.is_working = false;

        return false;
      }
      WeaponState::Showing | WeaponState::SwitchAttack | WeaponState::AimStart | WeaponState::AimEnd => {
        self.switch_state(hand, WeaponState::Idle, context);
      }
      WeaponState::Idle => self.enter_idle(hand, config, context),
      WeaponState::Fire => {
        if !hand.is_working || Self::get_rounds(context.objects, hand) == 0 {
          self.end_shots(hand, config, context);
        }
      }
      WeaponState::SwitchMode => {
        self.turn_fire_mode(hand, config);
        self.switch_state(hand, WeaponState::Idle, context);
      }
      WeaponState::ThrowStart => self.on_throw_ready(hand, context),
      WeaponState::ThrowHold => self.enter_throw(hand, config, context),
      // The hand is empty then, and draws what it holds next: the same weapon, the next one of its slot or none.
      WeaponState::Throw => {
        self.release_throw(hand, context);

        return false;
      }
      WeaponState::Strike => self.on_strike_end(hand, config, context),
      WeaponState::StrikeEnd => self.end_strike(hand, context),
    }

    true
  }

  /// Enters `state` and starts its motion and sounds (`OnStateSwitch`). A weapon that loads single cartridges enters
  /// its reload stage.
  pub(crate) fn switch_state(&mut self, hand: &mut WeaponHand, state: WeaponState, context: &mut HolderContext<'_>) {
    let Some(config) = self.find_config(hand, context) else {
      return;
    };
    let previous: WeaponState = hand.state;

    hand.state = state;

    match state {
      WeaponState::Idle => self.enter_idle(hand, config, context),
      WeaponState::Fire => {
        hand.is_single_shot = true;
        hand.shots = 0;
      }
      WeaponState::Reload if config.is_reload_by_round => self.enter_round_reload(hand, config, context),
      WeaponState::Reload => self.enter_reload(hand, config, context),
      WeaponState::Showing => {
        self.emit(hand, WeaponEventKind::Show, context);
        hand.is_pending = true;
        self.play_show(hand, config, context);
      }
      WeaponState::Hiding if previous != WeaponState::Hiding => {
        // The recoil stops where it stands (`on_weapon_hide`).
        self.row.recoil = None;
        self.lower_sights(hand, config, context);
        hand.is_working = false;
        Self::take_back_throw(hand);
        hand.strike = None;
        self.emit(hand, WeaponEventKind::Hide, context);
        self.play_hide(hand, config, context);
        hand.is_pending = true;
      }
      WeaponState::Hiding | WeaponState::SwitchMode | WeaponState::SwitchAttack => {}
      WeaponState::AimStart | WeaponState::AimEnd => self.play_aim_edge(hand, config, context),
      WeaponState::ThrowStart | WeaponState::ThrowHold | WeaponState::Throw => self.enter_throw(hand, config, context),
      WeaponState::Strike | WeaponState::StrikeEnd => self.enter_strike(hand, config, context),
    }
  }

  /// Enters idle: resets the shot count, allows other actions and plays the idle motion (`switch2_Idle`).
  fn enter_idle(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    hand.shots = 0;
    hand.is_pending = false;
    self.play_idle(hand, config, context);
  }

  /// Enters a reload: releases the trigger, marks the magazine for filling, and plays the sound and motion
  /// (`switch2_Reload`).
  fn enter_reload(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let rounds: u16 = Self::get_rounds(context.objects, hand);
    let is_misfired: bool = self.is_misfired(hand);
    let is_single: bool = self.is_single_reload(hand, config, context);

    hand.is_working = false;
    hand.needs_reload = true;
    self.emit(
      hand,
      WeaponEventKind::Reload {
        is_empty: rounds == 0,
        is_misfired: is_misfired && rounds > 0,
        is_single,
      },
      context,
    );
    self.play_reload(hand, is_single, config, context);
    hand.is_pending = true;
  }

  /// Enters the current stage of a reload by single cartridges and releases the trigger
  /// (`CWeaponShotgun::OnStateSwitch`). A full tube or a holder without cartridges closes the action at once.
  fn enter_round_reload(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    hand.is_working = false;

    let rounds: u16 = Self::get_rounds(context.objects, hand);

    if rounds >= config.magazine_size || self.find_reload_type(hand, config, context).is_none() {
      self.close_action(hand, config, context);
      hand.reload_stage = WeaponReloadStage::Close;

      return;
    }

    match hand.reload_stage {
      WeaponReloadStage::Open => {
        hand.was_empty = rounds == 0;
        self.emit(hand, WeaponEventKind::Open, context);
        self.play_action(hand, WeaponAction::Open, WeaponState::Reload, config, context);
        hand.is_pending = true;
      }
      WeaponReloadStage::AddCartridge => {
        self.emit(hand, WeaponEventKind::AddCartridge, context);
        self.play_action(hand, WeaponAction::AddCartridge, WeaponState::Reload, config, context);
        hand.is_pending = true;
      }
      WeaponReloadStage::Close | WeaponReloadStage::CloseEmpty => self.close_action(hand, config, context),
    }
  }

  /// Closes the action and allows other actions again (`switch2_EndReload`). A reload that began empty uses the
  /// empty sound and motion.
  fn close_action(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let rounds: u16 = if hand.was_empty {
      0
    } else {
      Self::get_rounds(context.objects, hand)
    };

    hand.is_pending = false;
    self.emit(
      hand,
      WeaponEventKind::Close {
        is_empty: hand.was_empty,
      },
      context,
    );
    self.play(
      hand,
      &[WeaponAction::Close],
      rounds,
      WeaponState::Reload,
      config,
      context,
    );
  }

  /// Moves a reload by single cartridges on after a motion (`CWeaponShotgun::OnAnimationEnd`). Opening leads to adding
  /// cartridges until none goes in, and closing leads to idle.
  fn on_round_reload_end(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    match hand.reload_stage {
      WeaponReloadStage::Open => {
        hand.reload_stage = WeaponReloadStage::AddCartridge;
        self.switch_state(hand, WeaponState::Reload, context);
      }
      WeaponReloadStage::AddCartridge => {
        if !self.add_cartridge(hand, config, context) {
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

  /// Switches to the next or previous fire mode, wrapping around the list (`UpdateFireMode`).
  pub(crate) fn turn_fire_mode(&mut self, hand: &WeaponHand, config: &WeaponConfig) {
    let count: usize = config.fire_modes.len();

    if count == 0 {
      return;
    }

    let mut item: RowMut<'_, WeaponItem> = self.get_item_or_new(hand.item, config);
    let step: usize = if hand.is_next_mode { 1 } else { count - 1 };

    item.fire_mode = u8::try_from((usize::from(item.fire_mode) + step) % count).unwrap_or(0);
  }
}
