use xrf_game_server::GameWeaponReport;
use xrf_game_state::{GameConditionModel, GameEffectModel, GameHandFrame, GameQuickModel, GameWeaponModel};
use xrf_game_ui::{UiCrosshair, UiHud, UiHudBar};

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::hud::game_hud_frame::GameHudFrame;

/// The player's heads-up display, built from a frame on the main thread: the wire crosshair while a firearm is drawn
/// and not aimed, a text readout of its rounds loaded and carried, fire mode and ammo, and the player's condition as
/// `CUIHudStatesWnd` shows it, bars of health, stamina, satiety and radiation under its lasting effects, and its quick
/// slots, each its key's number, section and count.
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

  /// Builds the HUD of `frame`: its drawn firearm with the crosshair from `config` opened by its dispersion through a
  /// lens whose half width has `half_width_tangent`, the player's condition and its quick slots; `None` with none of
  /// them.
  pub(crate) fn create(
    frame: GameHudFrame<'_>,
    (config, half_width_tangent): (&GameCrosshairConfig, f32),
  ) -> Option<UiHud> {
    let GameHudFrame {
      hand,
      weapon,
      condition,
      quick,
      is_crosshair_hidden,
    } = frame;
    // The readout stands while the frame draws a firearm, as its model counts it.
    let weapon: Option<&GameWeaponModel> = weapon.filter(|_| hand.is_some());
    let hand: Option<&GameHandFrame> = hand.filter(|_| !is_crosshair_hidden);

    if hand.is_none() && weapon.is_none() && condition.is_none() && quick.is_empty() {
      return None;
    }

    let mut hud: UiHud = UiHud::default();

    if let Some(hand) = hand {
      hud.crosshair = (!hand.hand.is_zoomed).then(|| UiCrosshair {
        radius: config.get_radius((hand.dispersion, half_width_tangent)),
        length: config.length,
        color: config.get_rgba(),
      });
    }

    if let Some(weapon) = weapon {
      let rounds: String = match weapon.fire_mode {
        Some(mode) => format!(
          "{}/{} {}",
          weapon.rounds,
          weapon.carried,
          GameWeaponReport::format_fire_mode(mode)
        ),
        None => format!("{}/{}", weapon.rounds, weapon.carried),
      };

      hud.readout = [Some(rounds), weapon.ammo.clone()].into_iter().flatten().collect();
    }

    if let Some(condition) = condition {
      hud.bars = Self::create_bars(condition);
      hud.effects = condition.effects.iter().map(Self::format_effect).collect();
    }

    hud.quick = quick.iter().map(Self::format_quick).collect();

    Some(hud)
  }

  /// Writes a lasting effect as its key, its stacks past one and its whole seconds left, rounded up so the last second
  /// shows until it runs out.
  pub(crate) fn format_effect(effect: &GameEffectModel) -> String {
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

  /// Writes a quick slot as its key's number, the section and how many of it are held, as the HUD's quick slot cell.
  pub(crate) fn format_quick(quick: &GameQuickModel) -> String {
    format!("{} {} x{}", quick.slot, quick.section, quick.count)
  }

  /// The condition's bars, health marked while it bleeds past the HUD's mark.
  fn create_bars(condition: &GameConditionModel) -> Vec<UiHudBar> {
    let bar = |name: &str, share: f32, color: [u8; 4]| UiHudBar {
      name: String::from(name),
      share,
      color,
      mark: None,
    };

    vec![
      UiHudBar {
        mark: (condition.bleeding > Self::BLEEDING_SHOWN).then(|| String::from("bleeding")),
        ..bar("health", condition.health, Self::HEALTH)
      },
      bar("stamina", condition.power, Self::POWER),
      bar("satiety", condition.satiety, Self::SATIETY),
      bar("radiation", condition.radiation, Self::RADIATION),
    ]
  }
}
