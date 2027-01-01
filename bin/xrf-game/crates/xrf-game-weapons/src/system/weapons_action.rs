use xrf_game_contract::WeaponCommand;

use crate::config::weapon_config::WeaponConfig;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hud::weapon_action::WeaponAction;
use crate::state::weapon_attack::WeaponAttack;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_reload_stage::WeaponReloadStage;
use crate::state::weapon_state::WeaponState;
use crate::state::weapon_zoom::WeaponZoom;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Applies `command`, as X-Ray's `CWeapon::Action` and its subclasses. A busy weapon ignores the trigger, reload and
  /// fire mode, but the trigger still stops a reload by single cartridges.
  pub(crate) fn act_on(&mut self, hand: &mut WeaponHand, command: WeaponCommand, context: &mut HolderContext<'_>) {
    let Some(config) = self.find_config(hand, context) else {
      return;
    };

    if let Some(throw) = &config.throw {
      self.act_on_throw(hand, command, throw, context);

      return;
    }

    if config.strike.is_some() {
      self.act_on_strike(hand, command, config, context);

      return;
    }

    match command {
      WeaponCommand::Fire { is_down } if hand.is_pending => {
        if is_down {
          self.stop_round_reload(hand, config, context);
        }
      }
      WeaponCommand::Fire { is_down: true } => self.press_trigger(hand, config, context),
      WeaponCommand::Fire { is_down: false } => hand.is_working = false,
      WeaponCommand::Aim { is_down } => self.aim(hand, is_down, config, context),
      WeaponCommand::ReleaseAll => {
        hand.is_working = false;
        self.take_back_strike(hand, context);
        self.aim(hand, false, config, context);
      }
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
        let rounds: u16 = Self::get_rounds(context.objects, hand);
        let is_misfired: bool = self.is_misfired(hand);

        if rounds < config.magazine_size || is_misfired {
          self.reload(hand, config, context);
        }
      }
      WeaponCommand::FireMode { is_next } if !hand.is_pending => {
        hand.is_next_mode = is_next;
        self.switch_fire_mode(hand, config, context);
      }
      WeaponCommand::NextAmmoType if !hand.is_pending => self.switch_ammo_type(hand, config, context),
      WeaponCommand::SwitchAttack if !hand.is_pending => self.switch_attack(hand, config, context),
      WeaponCommand::Reload
      | WeaponCommand::FireMode { .. }
      | WeaponCommand::NextAmmoType
      | WeaponCommand::SwitchAttack
      | WeaponCommand::Zoom { .. } => {}
    }
  }

  /// Applies a trigger press to a free weapon (`CWeapon::Action`, `CWeaponMagazined::FireStart`).
  ///
  /// A jammed weapon clicks, and an empty one clicks while idle, or reloads where it does by itself. A loaded one
  /// fires unless it is being drawn, put away or reloaded.
  fn press_trigger(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    if self.is_misfired(hand) {
      self.emit(hand, WeaponEventKind::EmptyClick { is_misfired: true }, context);

      if hand.motion.is_none() || !self.is_full_shot_motion(config) {
        self.switch_state(hand, WeaponState::Idle, context);
      }

      return;
    }

    if Self::get_rounds(context.objects, hand) == 0 {
      if config.is_reload_automatic && hand.state == WeaponState::Idle {
        self.reload(hand, config, context);
      }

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
      let is_misfired: bool = self.is_misfired(hand);

      self.emit(hand, WeaponEventKind::EmptyClick { is_misfired }, context);
    }
  }

  /// Stops a reload by single cartridges by the trigger: one more goes in, and the weapon idles after the current
  /// motion without one that closes the action (`CWeaponShotgun::Action`).
  fn stop_round_reload(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let is_adding: bool = matches!(
      hand.reload_stage,
      WeaponReloadStage::AddCartridge | WeaponReloadStage::CloseEmpty
    );

    if config.is_reload_by_round && hand.state == WeaponState::Reload && is_adding {
      self.add_cartridge(hand, config, context);
      hand.reload_stage = WeaponReloadStage::Close;
    }
  }

  /// Raises a free weapon to the sights while `kWPN_ZOOM` is held and lowers it on release, through the raise and lower
  /// motions where the hud has ones that end. A busy weapon is lowered without its motion.
  fn aim(&mut self, hand: &mut WeaponHand, is_down: bool, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    if !config.is_aim_enabled {
      return;
    }

    if is_down {
      if hand.is_aiming || hand.is_pending {
        return;
      }

      if hand.state != WeaponState::AimStart
        && self.has_ending_motion(hand, config, WeaponAction::AimStart, context.objects)
      {
        self.switch_state(hand, WeaponState::AimStart, context);
      }

      hand.is_aiming = true;
      self.play_idle(hand, config, context);
    } else if hand.is_aiming {
      if hand.state != WeaponState::AimEnd
        && !hand.is_pending
        && self.has_ending_motion(hand, config, WeaponAction::AimEnd, context.objects)
      {
        self.switch_state(hand, WeaponState::AimEnd, context);
      }

      self.lower_sights(hand, config, context);
    }
  }

  /// Switches the fire mode of an idle weapon with several modes in its own attack, at the end of the switch motion or
  /// at once without one that ends (`PlayAnimFireModeSwitch`).
  fn switch_fire_mode(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    if config.fire_modes.len() <= 1 || hand.state != WeaponState::Idle || hand.attack != WeaponAttack::Primary {
      return;
    }

    if self.has_ending_motion(hand, config, WeaponAction::SwitchMode, context.objects) {
      hand.is_pending = true;
      self.play_action(hand, WeaponAction::SwitchMode, WeaponState::SwitchMode, config, context);
    } else {
      self.turn_fire_mode(hand, config);
    }

    self.emit(hand, WeaponEventKind::SwitchMode, context);
  }
}
