use xrf_game_objects::ObjectRegistry;

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::event::weapon_event::WeaponEvent;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hud::hud_motion::HudMotion;
use crate::hud::weapon_action::WeaponAction;
use crate::hud::weapon_hud_config::WeaponHudConfig;
use crate::state::weapon_attack::WeaponAttack;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_motion_play::WeaponMotionPlay;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Plays a random variant of the hud's motion for `action` with the rounds loaded, which ends as `state`.
  pub(crate) fn play_action(
    &mut self,
    hand: &mut WeaponHand,
    action: WeaponAction,
    state: WeaponState,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    let rounds: u16 = Self::get_rounds(context.objects, hand);

    self.play(hand, &[action], rounds, state, config, context);
  }

  /// Plays a random variant of the motion that [`HudMotions::find`](crate::HudMotions::find) picks from `actions` with
  /// `rounds` loaded, which ends as `state` (`CHudItem::PlayHUDMotion`).
  ///
  /// Actions the hud has no motion for leave the last motion running, as in X-Ray. A state timed by its motion
  /// ([`WeaponState::is_timed_by_motion`]) plays nothing then, nor where its motion loops, so that it ends. A reload
  /// keeps the first mark that fills the magazine, a throw the first at which it lets go, and a strike the first at
  /// which it lands.
  pub(crate) fn play(
    &mut self,
    hand: &mut WeaponHand,
    actions: &[WeaponAction],
    rounds: u16,
    state: WeaponState,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    let is_timed: bool = state.is_timed_by_motion();

    if is_timed {
      hand.motion = None;
    }

    let configs: &WeaponConfigs = self.share_configs();
    let Some(hud) = configs.find_hud(config) else {
      return;
    };
    let Some((action, rounds)) = hud.motions.find(actions, rounds) else {
      log::debug!("Weapon '{}' has no hud motion of {actions:?}", hand.entity);

      return;
    };
    let variants: &[HudMotion] = hud.motions.get_variants(action, rounds);
    let variant: usize = Self::draw_below(
      self.next_stream(Self::MOTION_DOMAIN, hand.item, context.random),
      variants.len(),
    );
    let now: u64 = self.now;
    let (end, mark): (Option<u64>, Option<u64>) = match variants.get(variant) {
      Some(motion) => (
        motion.duration.map(|duration| now + u64::from(duration) * 1000),
        motion
          .duration
          .and_then(|_| match state {
            WeaponState::Reload => Self::find_mark(motion, |name| config.is_reload_mark(name)),
            WeaponState::Throw | WeaponState::Strike => Self::find_mark(motion, |_| true),
            _ => None,
          })
          .map(|mark| now + u64::from(mark) * 1000),
      ),
      None => (Some(now + u64::from(HudMotion::MISSING_DURATION) * 1000), None),
    };

    // One that loops would never end the state.
    if is_timed && end.is_none() {
      return;
    }

    hand.motion = Some(WeaponMotionPlay {
      action,
      rounds,
      variant: u8::try_from(variant).unwrap_or(0),
      started: now,
      end,
      state,
      mark,
    });
  }

  /// Returns whether the weapon's hud has a motion for `action` with the rounds loaded (`HudAnimationExist`).
  pub(crate) fn has_motion(
    &self,
    hand: &WeaponHand,
    config: &WeaponConfig,
    action: WeaponAction,
    objects: &ObjectRegistry,
  ) -> bool {
    self
      .get_configs()
      .find_hud(config)
      .is_some_and(|hud| hud.motions.find(&[action], Self::get_rounds(objects, hand)).is_some())
  }

  /// Returns whether the weapon's hud has a motion for `action` with the rounds loaded, and every variant of it ends.
  /// An action that waits for its motion never ends otherwise.
  pub(crate) fn has_ending_motion(
    &self,
    hand: &WeaponHand,
    config: &WeaponConfig,
    action: WeaponAction,
    objects: &ObjectRegistry,
  ) -> bool {
    self.get_configs().find_hud(config).is_some_and(|hud| {
      hud
        .motions
        .find(&[action], Self::get_rounds(objects, hand))
        .is_some_and(|(action, rounds)| {
          hud
            .motions
            .get_variants(action, rounds)
            .iter()
            .all(|motion| motion.duration.is_some())
        })
    })
  }

  /// Returns whether the motion of a shot plays out before the weapon idles (`rpm_anim_fix`).
  pub(crate) fn is_full_shot_motion(&self, config: &WeaponConfig) -> bool {
    self
      .get_configs()
      .find_hud(config)
      .is_none_or(|hud: &WeaponHudConfig| hud.is_full_shot_motion)
  }

  /// Plays the draw motion (`PlayAnimShow`).
  pub(crate) fn play_show(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    self.play_action(hand, WeaponAction::Draw, WeaponState::Showing, config, context);
  }

  /// Plays the holster motion (`PlayAnimHide`). The last motion ends in any case, so that a weapon without a holster
  /// motion is put away at once.
  pub(crate) fn play_hide(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    hand.motion = None;
    self.play_action(hand, WeaponAction::Holster, WeaponState::Hiding, config, context);
  }

  /// Plays the idle motion of an idle weapon, and the aimed one while aiming (`PlayAnimIdle`).
  ///
  /// The moving and sprinting idles loop in the same way and end nothing, so presentation picks them. A switch of the
  /// fire mode or the attack, which plays in idle, plays on to its end.
  pub(crate) fn play_idle(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    if hand.state != WeaponState::Idle || hand.is_pending {
      return;
    }

    let action: WeaponAction = if hand.is_aiming {
      WeaponAction::Aim
    } else {
      WeaponAction::Idle
    };

    self.play_action(hand, action, WeaponState::Idle, config, context);
  }

  /// Plays the raise or lower motion (`switch2_StartAim`, `switch2_EndAim`).
  pub(crate) fn play_aim_edge(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    let action: WeaponAction = if hand.state == WeaponState::AimStart {
      WeaponAction::AimStart
    } else {
      WeaponAction::AimEnd
    };
    let state: WeaponState = hand.state;

    self.play_action(hand, action, state, config, context);
  }

  /// Plays the motion of a shot before its round leaves, which it counts as loaded (`PlayAnimShoot`).
  pub(crate) fn play_shot(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let rounds: u16 = Self::get_rounds(context.objects, hand);
    let actions: &[WeaponAction] = if hand.is_aiming {
      &[WeaponAction::ShotAimed, WeaponAction::Shot]
    } else {
      &[WeaponAction::Shot]
    };

    self.play(hand, actions, rounds, WeaponState::Fire, config, context);
  }

  /// Returns whether a reload puts in one round alone, for a hud that shows it: one is missing, or the holder has no
  /// second one. A reload with another type of ammo loads the weapon anew.
  ///
  /// An empty weapon may switch its ammo type, as [`Self::has_cartridges`] does.
  pub(crate) fn is_single_reload(
    &self,
    hand: &WeaponHand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) -> bool {
    let ammo_type: u8 = Self::get_ammo_type(context.objects, hand);
    let rounds: u16 = Self::get_rounds(context.objects, hand);

    self.has_motion(hand, config, WeaponAction::ReloadOne, context.objects)
      && hand.next_ammo_type.is_none_or(|next| next == ammo_type)
      && (rounds + 1 == config.magazine_size || !self.has_cartridges(hand, config, context, 2))
  }

  /// Plays the reload motion (`PlayAnimReload`), which `is_single` for one round alone.
  ///
  /// A jam uses its clearing motion where the hud has one, which then only clears the jam.
  pub(crate) fn play_reload(
    &mut self,
    hand: &mut WeaponHand,
    is_single: bool,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    let rounds: u16 = Self::get_rounds(context.objects, hand);
    let action: WeaponAction = if rounds != 0
      && self.is_misfired(hand)
      && self.has_motion(hand, config, WeaponAction::ReloadJammed, context.objects)
    {
      hand.is_clearing_jam = true;

      WeaponAction::ReloadJammed
    } else if is_single {
      WeaponAction::ReloadOne
    } else {
      WeaponAction::Reload
    };

    self.play_action(hand, action, WeaponState::Reload, config, context);
  }

  /// Lowers the weapon from the sights and restarts the idle motion of an idle weapon (`OnZoomOut`).
  pub(crate) fn lower_sights(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    if !hand.is_aiming {
      return;
    }

    hand.is_aiming = false;
    self.play_idle(hand, config, context);
  }

  /// Adds an event of the drawn weapon, of the attack that it is in.
  pub(crate) fn emit(&self, hand: &WeaponHand, kind: WeaponEventKind, context: &mut HolderContext<'_>) {
    self.emit_of(hand, hand.attack, kind, context);
  }

  /// Adds an event of `attack` of the drawn weapon, whichever attack it is in.
  pub(crate) fn emit_of(
    &self,
    hand: &WeaponHand,
    attack: WeaponAttack,
    kind: WeaponEventKind,
    context: &mut HolderContext<'_>,
  ) {
    context.events.push(WeaponEvent {
      weapon: hand.item,
      owner: context.holder,
      config: self.get_hand_key(hand, attack, context),
      kind,
    });
  }

  /// Returns the rounds in the magazine of the weapon in `hand`.
  pub(crate) fn get_rounds(objects: &ObjectRegistry, hand: &WeaponHand) -> u16 {
    objects.get_magazine(hand.get_magazine()).map_or(0, |row| row.rounds)
  }

  /// Returns the loaded ammo type of the weapon in `hand`.
  pub(crate) fn get_ammo_type(objects: &ObjectRegistry, hand: &WeaponHand) -> u8 {
    objects.get_magazine(hand.get_magazine()).map_or(0, |row| row.ammo_type)
  }

  /// Returns the millisecond of the first mark of `motion` that opens after its start and whose name `is_meant`.
  fn find_mark(motion: &HudMotion, is_meant: impl Fn(&str) -> bool) -> Option<u32> {
    motion
      .marks
      .iter()
      .filter(|(name, time)| *time > 0 && is_meant(name))
      .map(|(_, time)| *time)
      .min()
  }
}
