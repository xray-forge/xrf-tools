use xrf_game_contract::WeaponCommand;

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_reload_stage::WeaponReloadStage;
use crate::state::weapon_state::WeaponState;
use crate::state::weapon_zoom::WeaponZoom;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Applies `command`, as X-Ray's `CWeapon::Action` and its subclasses. A busy weapon ignores the trigger, reload and
  /// fire mode, but the trigger still stops a shotgun's reload.
  pub(crate) fn act_on(&mut self, hand: &mut WeaponHand, command: WeaponCommand, context: &mut HolderContext<'_>) {
    let configs: &WeaponConfigs = self.share_configs();
    let Some(config) = configs.get(&hand.entity) else {
      return;
    };

    match command {
      WeaponCommand::Fire { is_down } if hand.is_pending => {
        if is_down {
          self.stop_tri_state(hand, config, context);
        }
      }
      WeaponCommand::Fire { is_down: true } => self.press_trigger(hand, config, context),
      WeaponCommand::Fire { is_down: false } => hand.is_working = false,
      WeaponCommand::Aim { is_down } => self.aim(hand, is_down, config, context),
      WeaponCommand::Zoom { is_in } if hand.is_aiming => {
        if let Some((item, sight)) = self.find_hand_sight(hand, config, context) {
          let steps_out: u8 = hand.zoom.get_steps_out(item);

          hand.zoom = WeaponZoom {
            item,
            steps_out: if is_in {
              steps_out.saturating_sub(1)
            } else {
              steps_out.saturating_add(1).min(sight.get_zoom_steps())
            },
          };
        }
      }
      WeaponCommand::Reload if !hand.is_pending => {
        let rounds: u16 = Self::get_rounds(context.objects, hand.item);
        let is_misfired: bool = self.is_misfired(hand.item);

        if rounds < config.magazine_size || is_misfired {
          self.reload(hand, config, context);
        }
      }
      WeaponCommand::FireMode { is_next } if !hand.is_pending => {
        hand.is_next_mode = is_next;
        self.switch_fire_mode(hand, config, context);
      }
      WeaponCommand::NextAmmoType if !hand.is_pending => self.switch_ammo_type(hand, config, context),
      WeaponCommand::Reload
      | WeaponCommand::FireMode { .. }
      | WeaponCommand::NextAmmoType
      | WeaponCommand::Zoom { .. } => {}
    }
  }

  /// Applies a trigger press to a free weapon (`CWeapon::Action`, `CWeaponMagazined::FireStart`).
  ///
  /// A jammed weapon clicks, and an empty one clicks while idle. A loaded one fires unless it is being drawn, put away
  /// or reloaded.
  fn press_trigger(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let is_misfired: bool = self.get_item_or_new(hand.item, config).is_misfired;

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

  /// Emits the click of an empty weapon while it is idle (`OnMagazineEmpty`).
  pub(crate) fn on_magazine_empty(&mut self, hand: &WeaponHand, context: &mut HolderContext<'_>) {
    if hand.state == WeaponState::Idle {
      let is_misfired: bool = self.is_misfired(hand.item);

      self.emit(hand, WeaponEventKind::EmptyClick { is_misfired }, context);
    }
  }

  /// Stops a shotgun's reload by the trigger: one more cartridge goes in, and the action closes after the current
  /// motion (`CWeaponShotgun::Action`).
  fn stop_tri_state(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let is_adding: bool = matches!(
      hand.reload_stage,
      WeaponReloadStage::AddCartridge | WeaponReloadStage::CloseEmpty
    );

    if config.is_tri_state_reload && hand.state == WeaponState::Reload && is_adding {
      self.add_cartridge(hand, config, context);
      hand.reload_stage = WeaponReloadStage::Close;
    }
  }

  /// Raises a free weapon to the sights while `kWPN_ZOOM` is held and lowers it on release, through the raise and lower
  /// motions where the hud has them.
  fn aim(&mut self, hand: &mut WeaponHand, is_down: bool, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    if !config.is_aim_enabled {
      return;
    }

    if is_down {
      if hand.is_aiming || hand.is_pending {
        return;
      }

      if hand.state != WeaponState::AimStart && self.has_motion(config, "anm_idle_aim_start") {
        self.switch_state(hand, WeaponState::AimStart, context);
      }

      hand.is_aiming = true;
      self.play_idle(hand, config, context);
    } else if hand.is_aiming {
      if hand.state != WeaponState::AimEnd && self.has_motion(config, "anm_idle_aim_end") {
        self.switch_state(hand, WeaponState::AimEnd, context);
      }

      self.lower_sights(hand, config, context);
    }
  }

  /// Switches the fire mode of an idle weapon with several modes, at the end of the switch motion or at once without
  /// one (`PlayAnimFireModeSwitch`).
  fn switch_fire_mode(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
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
      self.play(hand, alias, WeaponState::SwitchMode, config, context);
    } else {
      self.turn_fire_mode(hand, config);
    }

    self.emit(hand, WeaponEventKind::SwitchMode, context);
  }
}
