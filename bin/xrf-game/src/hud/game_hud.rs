use xrf_game_developer::{DeveloperCrosshair, DeveloperHud, DeveloperHudBar};

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::state::game_condition_frame::GameConditionFrame;
use crate::state::game_effect_frame::GameEffectFrame;
use crate::state::game_weapon_frame::GameWeaponFrame;

/// The player's heads-up display, built from a frame on the main thread: the wire crosshair while a firearm is drawn
/// and not aimed, a text readout of its rounds loaded and carried, fire mode and ammo, and the player's condition as
/// `CUIHudStatesWnd` shows it, bars of health, stamina, satiety and radiation under its lasting effects.
pub(crate) struct GameHud;

impl GameHud {
  /// Bar colours: health red, stamina yellow, satiety amber, radiation green.
  const HEALTH: [u8; 4] = [200, 60, 55, 230];
  const POWER: [u8; 4] = [210, 195, 80, 230];
  const SATIETY: [u8; 4] = [200, 135, 60, 230];
  const RADIATION: [u8; 4] = [110, 200, 90, 230];

  /// Bleeding above which health is marked, as `CUIHudStatesWnd::UpdateHealth` lights its drop past `BleedingSpeed()`
  /// 0.01.
  const BLEEDING_SHOWN: f32 = 0.01;

  /// Builds the HUD of `weapon`, the frame's drawn firearm, with the crosshair from `config` opened by its dispersion
  /// through a lens whose half width has `half_width_tangent`, and of `condition`, the player's; `None` with neither.
  pub(crate) fn create(
    (weapon, condition): (Option<&GameWeaponFrame>, Option<&GameConditionFrame>),
    (config, half_width_tangent): (&GameCrosshairConfig, f32),
  ) -> Option<DeveloperHud> {
    if weapon.is_none() && condition.is_none() {
      return None;
    }

    let mut hud: DeveloperHud = DeveloperHud::default();

    if let Some(weapon) = weapon {
      hud.crosshair = (!weapon.hand.is_zoomed).then(|| DeveloperCrosshair {
        radius: config.get_radius((weapon.dispersion, half_width_tangent)),
        length: config.length,
        color: config.get_rgba(),
      });

      let rounds: String = match weapon.fire_mode {
        Some(mode) => format!("{}/{} {}", weapon.rounds, weapon.carried, Self::format_fire_mode(mode)),
        None => format!("{}/{}", weapon.rounds, weapon.carried),
      };

      hud.readout = [Some(rounds), weapon.ammo.clone()].into_iter().flatten().collect();
    }

    if let Some(condition) = condition {
      hud.bars = Self::create_bars(condition);
      hud.effects = condition.effects.iter().map(Self::format_effect).collect();
    }

    Some(hud)
  }

  /// Names a fire mode by its queue as X-Ray's HUD does: `A` for automatic (a queue of -1), else the shots a pull fires.
  pub(crate) fn format_fire_mode(queue: i8) -> String {
    if queue < 0 {
      String::from("A")
    } else {
      queue.to_string()
    }
  }

  /// Writes a lasting effect as its key, its stacks past one and its whole seconds left, rounded up so the last second
  /// shows until it runs out.
  pub(crate) fn format_effect(effect: &GameEffectFrame) -> String {
    let stacks: String = if effect.stacks > 1 {
      format!(" x{}", effect.stacks)
    } else {
      String::new()
    };

    match effect.remaining {
      Some(remaining) => format!("{}{stacks} {} s", effect.key, remaining.as_secs_f32().ceil()),
      None => format!("{}{stacks}", effect.key),
    }
  }

  /// The condition's bars, health marked while it bleeds past the HUD's mark.
  fn create_bars(condition: &GameConditionFrame) -> Vec<DeveloperHudBar> {
    let bar = |name: &str, share: f32, color: [u8; 4]| DeveloperHudBar {
      name: String::from(name),
      share,
      color,
      mark: None,
    };

    vec![
      DeveloperHudBar {
        mark: (condition.bleeding > Self::BLEEDING_SHOWN).then(|| String::from("bleeding")),
        ..bar("health", condition.health, Self::HEALTH)
      },
      bar("stamina", condition.power, Self::POWER),
      bar("satiety", condition.satiety, Self::SATIETY),
      bar("radiation", condition.radiation, Self::RADIATION),
    ]
  }
}
