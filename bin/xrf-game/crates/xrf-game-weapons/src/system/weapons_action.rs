use std::sync::Arc;

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::state::weapon_command::WeaponCommand;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_reload_stage::WeaponReloadStage;
use crate::state::weapon_state::WeaponState;
use crate::system::weapons::Weapons;
use crate::system::weapons_context::WeaponsContext;

impl Weapons {
  /// `CWeapon::Action` down the classes: a busy weapon takes neither trigger nor reload nor mode, save a shotgun's
  /// trigger stopping its reload.
  pub(crate) fn act_on(&mut self, hand: &mut WeaponHand, command: WeaponCommand, context: &mut WeaponsContext<'_>) {
    let configs: Arc<WeaponConfigs> = self.share_configs();
    let Some(config) = configs.get(&hand.section) else {
      return;
    };

    match command {
      WeaponCommand::Fire { is_down } if hand.is_pending => {
        if is_down {
          self.stop_tri_state(hand, (config, context));
        }
      }
      WeaponCommand::Fire { is_down: true } => self.press_trigger(hand, (config, context)),
      WeaponCommand::Fire { is_down: false } => hand.is_working = false,
      WeaponCommand::Aim { is_down } => self.aim(hand, is_down, (config, context)),
      WeaponCommand::Reload if !hand.is_pending => {
        let rounds: u16 = Self::get_rounds(context.objects, hand.item);
        let is_misfired: bool = self.items.get(&hand.item).is_some_and(|item| item.is_misfired);

        if rounds < config.magazine_size || is_misfired {
          self.reload(hand, (config, context));
        }
      }
      WeaponCommand::FireMode { is_next } if !hand.is_pending => {
        hand.is_next_mode = is_next;
        self.switch_fire_mode(hand, (config, context));
      }
      WeaponCommand::NextAmmoType if !hand.is_pending => self.switch_ammo_type(hand, (config, context)),
      WeaponCommand::Reload | WeaponCommand::FireMode { .. } | WeaponCommand::NextAmmoType => {}
    }
  }

  /// The trigger pressed on a free weapon: a jammed one clicks, an empty one clicks when idle, a loaded one fires
  /// unless it is drawing, putting away or reloading (`CWeapon::Action`, `CWeaponMagazined::FireStart`).
  fn press_trigger(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut WeaponsContext<'_>)) {
    let is_misfired: bool = self.get_item_or_new((hand.item, config)).is_misfired;

    if is_misfired {
      self.emit(hand, WeaponEventKind::EmptyClick { is_misfired: true }, context);

      if hand.motion.is_none() || !self.is_full_shot_motion(config) {
        self.switch_state(hand, WeaponState::Idle, context);
      }

      return;
    }

    if Self::get_rounds(context.objects, hand.item) == 0 {
      if hand.state != WeaponState::Reload {
        self.on_magazine_empty(hand, context);
      }

      return;
    }

    if hand.is_working
      || matches!(
        hand.state,
        WeaponState::Reload | WeaponState::Showing | WeaponState::Hiding
      )
    {
      return;
    }

    hand.is_working = true;
    self.switch_state(hand, WeaponState::Fire, context);
  }

  /// `OnMagazineEmpty`: an idle weapon clicks empty.
  pub(crate) fn on_magazine_empty(&mut self, hand: &WeaponHand, context: &mut WeaponsContext<'_>) {
    if hand.state == WeaponState::Idle {
      let is_misfired: bool = self.items.get(&hand.item).is_some_and(|item| item.is_misfired);

      self.emit(hand, WeaponEventKind::EmptyClick { is_misfired }, context);
    }
  }

  /// `CWeaponShotgun::Action`: the trigger during a shell-by-shell reload adds one more cartridge and closes after the
  /// motion playing.
  fn stop_tri_state(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut WeaponsContext<'_>)) {
    let is_adding: bool = matches!(
      hand.reload_stage,
      WeaponReloadStage::AddCartridge | WeaponReloadStage::CloseEmpty
    );

    if config.is_tri_state_reload && hand.state == WeaponState::Reload && is_adding {
      self.add_cartridge(hand, (config, context));
      hand.reload_stage = WeaponReloadStage::Close;
    }
  }

  /// `kWPN_ZOOM` held: raised to the sights while free, through the raise motion where the section has one, and
  /// lowered on release through the lower motion.
  fn aim(&mut self, hand: &mut WeaponHand, is_down: bool, (config, context): (&WeaponConfig, &mut WeaponsContext<'_>)) {
    if !config.is_zoom_enabled {
      return;
    }

    if is_down {
      if hand.is_zoomed || hand.is_pending {
        return;
      }

      if hand.state != WeaponState::AimStart && self.has_motion(config, "anm_idle_aim_start") {
        self.switch_state(hand, WeaponState::AimStart, context);
      }

      hand.is_zoomed = true;
      self.play_idle(hand, (config, context));
    } else if hand.is_zoomed {
      if hand.state != WeaponState::AimEnd && self.has_motion(config, "anm_idle_aim_end") {
        self.switch_state(hand, WeaponState::AimEnd, context);
      }

      self.zoom_out(hand, (config, context));
    }
  }

  /// `PlayAnimFireModeSwitch`: an idle weapon of several modes turns its mode at the switch motion's end, or at once
  /// where the section has none.
  fn switch_fire_mode(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut WeaponsContext<'_>)) {
    if config.fire_modes.len() <= 1 || hand.state != WeaponState::Idle {
      return;
    }

    if self.has_motion(config, "anm_switch_mode") {
      let alias: &str =
        if Self::get_rounds(context.objects, hand.item) == 0 && self.has_motion(config, "anm_switch_mode_empty") {
          "anm_switch_mode_empty"
        } else {
          "anm_switch_mode"
        };

      hand.is_pending = true;
      self.play(hand, (alias, WeaponState::SwitchMode), (config, context));
    } else {
      self.turn_fire_mode(hand, config);
    }

    self.emit(hand, WeaponEventKind::SwitchMode, context);
  }
}
