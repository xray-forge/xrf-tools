use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::definition::weapon_kind::WeaponKind;
use crate::event::weapon_event::WeaponEvent;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hud::hud_motion::HudMotion;
use crate::hud::weapon_hud_config::WeaponHudConfig;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_motion_play::WeaponMotionPlay;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Mark that only shows the rounds of a model that shows them.
  const BULLETS_MARK: &'static str = "lmg_reload";

  /// Plays a random variant of `alias`, which ends as `state` (`CHudItem::PlayHUDMotion`).
  ///
  /// An alias the hud lacks leaves the last motion running, as in X-Ray. A reload keeps the first mark that fills the
  /// magazine.
  pub(crate) fn play(
    &mut self,
    hand: &mut WeaponHand,
    alias: &str,
    state: WeaponState,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    let configs: &WeaponConfigs = self.share_configs();
    let Some(hud) = configs.get_hud(&config.hud) else {
      return;
    };

    if !hud.motions.has(alias) {
      log::debug!("Weapon '{}' has no hud motion {alias}", hand.section);

      return;
    }

    let variants: &[HudMotion] = hud.motions.get_variants(alias);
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
          .and(Self::find_reload_mark(motion, config))
          .filter(|_| state == WeaponState::Reload)
          .map(|mark| now + u64::from(mark) * 1000),
      ),
      None => (Some(now + u64::from(HudMotion::MISSING_DURATION) * 1000), None),
    };

    hand.motion = Some(WeaponMotionPlay {
      alias: String::from(alias),
      variant: u8::try_from(variant).unwrap_or(0),
      started: now,
      end,
      state,
      mark,
    });
  }

  /// Returns whether the weapon's hud has `alias` (`HudAnimationExist`).
  pub(crate) fn has_motion(&self, config: &WeaponConfig, alias: &str) -> bool {
    self
      .get_configs()
      .get_hud(&config.hud)
      .is_some_and(|hud| hud.motions.has(alias))
  }

  /// Returns whether the motion of a shot plays out before the weapon idles (`rpm_anim_fix`).
  pub(crate) fn is_full_shot_motion(&self, config: &WeaponConfig) -> bool {
    self
      .get_configs()
      .get_hud(&config.hud)
      .is_none_or(|hud: &WeaponHudConfig| hud.is_full_shot_motion)
  }

  /// Plays the draw motion by the rounds loaded (`PlayAnimShow`).
  pub(crate) fn play_show(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let alias: String = self.pick_by_rounds(hand, "anm_show", "anm_show_empty", config, context.objects);

    self.play(hand, &alias, WeaponState::Showing, config, context);
  }

  /// Plays the holster motion by the rounds loaded (`PlayAnimHide`).
  pub(crate) fn play_hide(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let alias: String = self.pick_by_rounds(hand, "anm_hide", "anm_hide_empty", config, context.objects);

    self.play(hand, &alias, WeaponState::Hiding, config, context);
  }

  /// Plays the idle motion of an idle weapon by the rounds loaded, and the aimed one while aiming (`PlayAnimIdle`).
  ///
  /// The moving and sprinting idles loop in the same way and end nothing, so presentation picks them.
  pub(crate) fn play_idle(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    if hand.state != WeaponState::Idle {
      return;
    }

    let (full, empty): (&str, &str) = if hand.is_zoomed {
      ("anm_idle_aim", "anm_idle_aim_empty")
    } else {
      ("anm_idle", "anm_idle_empty")
    };
    let alias: String = self.pick_by_rounds(hand, full, empty, config, context.objects);

    self.play(hand, &alias, WeaponState::Idle, config, context);
  }

  /// Plays the raise or lower motion, and the empty one for an empty magazine (`switch2_StartAim`, `switch2_EndAim`).
  pub(crate) fn play_aim_edge(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    let base: &str = if hand.state == WeaponState::AimStart {
      "anm_idle_aim_start"
    } else {
      "anm_idle_aim_end"
    };
    let empty: String = format!("{base}_empty");
    let alias: &str = if Self::get_rounds(context.objects, hand.item) == 0 && self.has_motion(config, &empty) {
      &empty
    } else {
      base
    };
    let state: WeaponState = hand.state;

    self.play(hand, alias, state, config, context);
  }

  /// Plays the motion of a shot before its round leaves (`PlayAnimShoot`).
  ///
  /// The last round and aiming have motions of their own where the hud gives them. A double barrel uses the barrels
  /// loaded.
  pub(crate) fn play_shot(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let rounds: u16 = Self::get_rounds(context.objects, hand.item);
    let alias: &str = match config.kind {
      WeaponKind::DoubleBarrel if rounds == 1 => "anm_shot_1",
      WeaponKind::DoubleBarrel => "anm_shot_2",
      _ if rounds > 1 || !self.has_motion(config, "anm_shot_l") => {
        if hand.is_zoomed && self.has_motion(config, "anm_shots_aim") {
          "anm_shots_aim"
        } else {
          "anm_shots"
        }
      }
      _ if hand.is_zoomed && self.has_motion(config, "anm_shots_aim_l") => "anm_shots_aim_l",
      _ => "anm_shot_l",
    };

    self.play(hand, alias, WeaponState::Fire, config, context);
  }

  /// Plays the reload motion (`PlayAnimReload`).
  ///
  /// A jam uses its clearing motion where the hud has one, which then only clears the jam. An empty magazine uses the
  /// empty reload. A double barrel loads one barrel or both by the rounds it holds and carries.
  pub(crate) fn play_reload(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let rounds: u16 = Self::get_rounds(context.objects, hand.item);
    let is_misfired: bool = self.is_misfired(hand.item);
    let alias: &str = if config.kind == WeaponKind::DoubleBarrel {
      let ammo_type: u8 = Self::get_ammo_type(context.objects, hand.item);
      let is_same_type: bool = hand.next_ammo_type.is_none_or(|next| next == ammo_type);

      if (rounds == 1 || !self.has_cartridges(hand, config, context, 2)) && is_same_type {
        "anm_reload_1"
      } else {
        "anm_reload_2"
      }
    } else if is_misfired && rounds != 0 && self.has_motion(config, "anm_reload_misfire") {
      hand.is_clearing_jam = true;

      "anm_reload_misfire"
    } else if rounds == 0 && self.has_motion(config, "anm_reload_empty") {
      "anm_reload_empty"
    } else {
      "anm_reload"
    };

    self.play(hand, alias, WeaponState::Reload, config, context);
  }

  /// Lowers the weapon from the sights and restarts the idle motion of an idle weapon (`OnZoomOut`).
  pub(crate) fn zoom_out(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    if !hand.is_zoomed {
      return;
    }

    hand.is_zoomed = false;
    self.play_idle(hand, config, context);
  }

  /// Adds an event of the drawn weapon.
  pub(crate) fn emit(&self, hand: &WeaponHand, kind: WeaponEventKind, context: &mut HolderContext<'_>) {
    context.events.push(WeaponEvent {
      weapon: hand.item,
      owner: context.holder,
      section: hand.section.clone(),
      kind,
    });
  }

  /// Returns the rounds in the magazine of `weapon`.
  pub(crate) fn get_rounds(objects: &ObjectRegistry, weapon: ObjectId) -> u16 {
    objects.get_weapons().get(weapon).map_or(0, |row| row.rounds)
  }

  /// Returns the loaded ammo type of `weapon`.
  pub(crate) fn get_ammo_type(objects: &ObjectRegistry, weapon: ObjectId) -> u8 {
    objects.get_weapons().get(weapon).map_or(0, |row| row.ammo_type)
  }

  /// Returns the alias of `(full, empty)` for the rounds loaded. The empty one needs an empty magazine and a hud that
  /// has it. A double barrel uses its numbered alias, `_0` to `_2`.
  fn pick_by_rounds(
    &self,
    hand: &WeaponHand,
    full: &str,
    empty: &str,
    config: &WeaponConfig,
    objects: &ObjectRegistry,
  ) -> String {
    let rounds: u16 = Self::get_rounds(objects, hand.item);

    if config.kind == WeaponKind::DoubleBarrel {
      return format!("{full}_{}", rounds.min(2));
    }

    if rounds == 0 && self.has_motion(config, empty) {
      String::from(empty)
    } else {
      String::from(full)
    }
  }

  /// Returns the millisecond at which a reload motion fills the magazine.
  ///
  /// It is the first mark that opens after the start of the motion, named by the section's `motion_mark_reload` where
  /// it gives one. The mark of a model that shows its rounds never counts.
  fn find_reload_mark(motion: &HudMotion, config: &WeaponConfig) -> Option<u32> {
    motion
      .marks
      .iter()
      .filter(|(name, time)| {
        *time > 0
          && config.reload_mark.as_ref().is_none_or(|mark| mark == name)
          && !(config.has_bullet_bones && name == Self::BULLETS_MARK)
      })
      .map(|(_, time)| *time)
      .min()
  }
}
