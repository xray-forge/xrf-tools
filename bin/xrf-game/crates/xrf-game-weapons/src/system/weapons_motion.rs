use std::sync::Arc;

use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::config::weapon_kind::WeaponKind;
use crate::event::weapon_event::WeaponEvent;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hud::hud_motion::HudMotion;
use crate::hud::weapon_hud_config::WeaponHudConfig;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_motion_play::WeaponMotionPlay;
use crate::state::weapon_state::WeaponState;
use crate::system::weapons::Weapons;
use crate::system::weapons_context::WeaponsContext;

impl Weapons {
  /// The mark a model showing its rounds passes only to show them.
  const BULLETS_MARK: &'static str = "lmg_reload";

  /// `CHudItem::PlayHUDMotion`: plays a variant of `alias` drawn at random, ending as `state` at its length; an alias
  /// the hud section lacks plays nothing and leaves the last motion running, as X-Ray does. A reload's motion keeps
  /// its first mark that reloads.
  pub(crate) fn play(
    &mut self,
    hand: &mut WeaponHand,
    (alias, state): (&str, WeaponState),
    (config, context): (&WeaponConfig, &mut WeaponsContext<'_>),
  ) {
    let configs: Arc<WeaponConfigs> = self.share_configs();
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

  /// Whether the weapon's hud section names `alias`, `HudAnimationExist`.
  pub(crate) fn has_motion(&self, config: &WeaponConfig, alias: &str) -> bool {
    self
      .get_configs()
      .get_hud(&config.hud)
      .is_some_and(|hud| hud.motions.has(alias))
  }

  /// Whether a pull's motion plays out before the weapon idles (`rpm_anim_fix`).
  pub(crate) fn is_full_shot_motion(&self, config: &WeaponConfig) -> bool {
    self
      .get_configs()
      .get_hud(&config.hud)
      .is_none_or(|hud: &WeaponHudConfig| hud.is_full_shot_motion)
  }

  /// `PlayAnimShow`: the empty draw where the magazine is empty, a double barrel's by its rounds.
  pub(crate) fn play_show(
    &mut self,
    hand: &mut WeaponHand,
    (config, context): (&WeaponConfig, &mut WeaponsContext<'_>),
  ) {
    let alias: String = self.pick_by_rounds(hand, ("anm_show", "anm_show_empty"), (config, context.objects));

    self.play(hand, (&alias, WeaponState::Showing), (config, context));
  }

  /// `PlayAnimHide`, chosen as the draw is.
  pub(crate) fn play_hide(
    &mut self,
    hand: &mut WeaponHand,
    (config, context): (&WeaponConfig, &mut WeaponsContext<'_>),
  ) {
    let alias: String = self.pick_by_rounds(hand, ("anm_hide", "anm_hide_empty"), (config, context.objects));

    self.play(hand, (&alias, WeaponState::Hiding), (config, context));
  }

  /// `PlayAnimIdle`, only while idle: the aimed idle while aiming, chosen as the draw is. The moving and sprinting
  /// idles loop as this does and end nothing; presentation picks them by how the player moves.
  pub(crate) fn play_idle(
    &mut self,
    hand: &mut WeaponHand,
    (config, context): (&WeaponConfig, &mut WeaponsContext<'_>),
  ) {
    if hand.state != WeaponState::Idle {
      return;
    }

    let pair: (&str, &str) = if hand.is_zoomed {
      ("anm_idle_aim", "anm_idle_aim_empty")
    } else {
      ("anm_idle", "anm_idle_empty")
    };
    let alias: String = self.pick_by_rounds(hand, pair, (config, context.objects));

    self.play(hand, (&alias, WeaponState::Idle), (config, context));
  }

  /// `switch2_StartAim` and `switch2_EndAim`: the raise or lower, its empty one where the magazine is empty.
  pub(crate) fn play_aim_edge(
    &mut self,
    hand: &mut WeaponHand,
    (config, context): (&WeaponConfig, &mut WeaponsContext<'_>),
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

    self.play(hand, (alias, state), (config, context));
  }

  /// `PlayAnimShoot` before the round leaves: the last round's motion where the section has one, the aimed ones while
  /// aiming; a double barrel's by the barrels loaded.
  pub(crate) fn play_shot(
    &mut self,
    hand: &mut WeaponHand,
    (config, context): (&WeaponConfig, &mut WeaponsContext<'_>),
  ) {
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

    self.play(hand, (alias, WeaponState::Fire), (config, context));
  }

  /// `PlayAnimReload`: a jam's clearing motion where the section has one, which only clears it, the empty reload where
  /// the magazine is empty; a double barrel loads one barrel or both by what it holds and carries.
  pub(crate) fn play_reload(
    &mut self,
    hand: &mut WeaponHand,
    (config, context): (&WeaponConfig, &mut WeaponsContext<'_>),
  ) {
    let rounds: u16 = Self::get_rounds(context.objects, hand.item);
    let is_misfired: bool = self.items.get(&hand.item).is_some_and(|item| item.is_misfired);
    let alias: &str = if config.kind == WeaponKind::DoubleBarrel {
      let ammo_type: u8 = Self::get_ammo_type(context.objects, hand.item);
      let is_same_type: bool = hand.next_ammo_type.is_none_or(|next| next == ammo_type);

      if (rounds == 1 || !Self::has_cartridges(hand, (config, context), 2)) && is_same_type {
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

    self.play(hand, (alias, WeaponState::Reload), (config, context));
  }

  /// `OnZoomOut`: lowered from the sights, the idle playing anew while idle.
  pub(crate) fn zoom_out(
    &mut self,
    hand: &mut WeaponHand,
    (config, context): (&WeaponConfig, &mut WeaponsContext<'_>),
  ) {
    if !hand.is_zoomed {
      return;
    }

    hand.is_zoomed = false;
    self.play_idle(hand, (config, context));
  }

  /// Hands on what the drawn weapon did.
  pub(crate) fn emit(&self, hand: &WeaponHand, kind: WeaponEventKind, context: &mut WeaponsContext<'_>) {
    context.events.push(WeaponEvent {
      weapon: hand.item,
      owner: context.player,
      section: hand.section.clone(),
      kind,
    });
  }

  /// Rounds in `weapon`'s magazine.
  pub(crate) fn get_rounds(objects: &ObjectRegistry, weapon: ObjectId) -> u16 {
    objects.get_weapons().get(weapon).map_or(0, |row| row.rounds)
  }

  /// The loaded ammo type of `weapon`.
  pub(crate) fn get_ammo_type(objects: &ObjectRegistry, weapon: ObjectId) -> u8 {
    objects.get_weapons().get(weapon).map_or(0, |row| row.ammo_type)
  }

  /// The alias of `(full, empty)` by the rounds loaded: the empty one where the magazine is empty and the section has
  /// it; a double barrel's numbered by its rounds, `_0` to `_2`.
  fn pick_by_rounds(
    &self,
    hand: &WeaponHand,
    (full, empty): (&str, &str),
    (config, objects): (&WeaponConfig, &ObjectRegistry),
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

  /// The millisecond a reload motion fills the magazine at: its first mark interval that opens after its start, of the
  /// section's `motion_mark_reload` name where it gives one, and never the rounds model's own mark.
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
