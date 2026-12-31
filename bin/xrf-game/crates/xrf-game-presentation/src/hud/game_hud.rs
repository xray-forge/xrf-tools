use xrf_game_server::GameWeaponReport;
use xrf_game_state::{GameConditionModel, GameEffectModel, GameHandFrame, GameQuickModel, GameWeaponModel};
use xrf_game_ui::{UiCrosshair, UiHud, UiHudBar};

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::hud::game_hud_frame::GameHudFrame;

/// Builds the player's HUD from a frame on the main thread.
///
/// It has the crosshair of a weapon that is not aimed, a readout of its rounds, fire mode and ammo or of how many are
/// left to throw, a bar while a throw is charged, and the quick slots. The condition shows as in `CUIHudStatesWnd`:
/// bars of health, stamina, satiety and radiation, with the lasting effects.
pub(crate) struct GameHud;

impl GameHud {
  /// Colours of the health, stamina, satiety and radiation bars.
  const HEALTH: [u8; 4] = [200, 60, 55, 230];
  const POWER: [u8; 4] = [210, 195, 80, 230];
  const SATIETY: [u8; 4] = [200, 135, 60, 230];
  const RADIATION: [u8; 4] = [110, 200, 90, 230];

  /// Colour of the bar that shows how far a throw is charged.
  const THROW: [u8; 4] = [225, 225, 220, 230];

  /// Bleeding above which health is marked, the 0.01 of `CUIHudStatesWnd::UpdateHealth`.
  const BLEEDING_SHOWN: f32 = 0.01;

  /// Creates the HUD of `frame`, or `None` when it has nothing to show.
  ///
  /// The crosshair opens with the firearm's dispersion, seen through a lens whose half width has `half_width_tangent`.
  pub(crate) fn create(
    frame: GameHudFrame<'_>,
    config: &GameCrosshairConfig,
    half_width_tangent: f32,
  ) -> Option<UiHud> {
    let GameHudFrame {
      hand,
      weapon,
      condition,
      quick,
      is_crosshair_hidden,
    } = frame;
    // The readout shows only while the frame draws a weapon.
    let weapon: Option<&GameWeaponModel> = weapon.filter(|_| hand.is_some());
    let throw_charge: Option<f32> = hand.and_then(|hand| hand.throw_charge);
    let hand: Option<&GameHandFrame> = hand.filter(|_| !is_crosshair_hidden);

    if hand.is_none() && weapon.is_none() && condition.is_none() && quick.is_empty() {
      return None;
    }

    let mut hud: UiHud = UiHud::default();

    if let Some(hand) = hand {
      hud.crosshair = (!hand.hand.is_aiming).then(|| UiCrosshair {
        radius: config.get_radius(hand.dispersion, half_width_tangent),
        length: config.length,
        color: config.get_rgba(),
      });
    }

    if let Some(weapon) = weapon {
      // One that strikes has neither rounds nor others of its kind to count.
      let rounds: Option<String> = match weapon.fire_mode {
        Some(mode) => Some(format!(
          "{}/{} {}",
          weapon.rounds,
          weapon.carried,
          GameWeaponReport::format_fire_mode(mode)
        )),
        None if weapon.magazine_size == 0 => weapon.ammo.as_ref().map(|_| weapon.carried.to_string()),
        None => Some(format!("{}/{}", weapon.rounds, weapon.carried)),
      };

      hud.readout = [rounds, weapon.ammo.as_ref().map(ToString::to_string)]
        .into_iter()
        .flatten()
        .collect();
    }

    if let Some(condition) = condition {
      hud.bars = Self::create_bars(condition);
      hud.effects = condition.effects.iter().map(Self::format_effect).collect();
    }

    hud
      .bars
      .extend(throw_charge.map(|share| Self::create_bar("throw", share, Self::THROW)));
    hud.quick = quick.iter().map(Self::format_quick).collect();

    Some(hud)
  }

  /// Formats an effect as its key, its stacks when more than one, and its remaining whole seconds, rounded up.
  pub(crate) fn format_effect(effect: &GameEffectModel) -> String {
    let stacks: String = if effect.stacks > 1 {
      format!(" x{}", effect.stacks)
    } else {
      String::new()
    };

    match effect.remaining {
      Some(remaining) => format!("{}{stacks} {remaining} s", effect.key),
      None => format!("{}{stacks}", effect.key),
    }
  }

  /// Formats a quick slot as its number, its entity and the count held.
  pub(crate) fn format_quick(quick: &GameQuickModel) -> String {
    format!("{} {} x{}", quick.slot, quick.entity, quick.count)
  }

  /// Creates the condition's bars, marking health while the bleeding exceeds [`Self::BLEEDING_SHOWN`].
  fn create_bars(condition: &GameConditionModel) -> Vec<UiHudBar> {
    vec![
      UiHudBar {
        mark: (condition.bleeding > Self::BLEEDING_SHOWN).then(|| String::from("bleeding")),
        ..Self::create_bar("health", condition.health, Self::HEALTH)
      },
      Self::create_bar("stamina", condition.power, Self::POWER),
      Self::create_bar("satiety", condition.satiety, Self::SATIETY),
      Self::create_bar("radiation", condition.radiation, Self::RADIATION),
    ]
  }

  fn create_bar(name: &str, share: f32, color: [u8; 4]) -> UiHudBar {
    UiHudBar {
      name: String::from(name),
      share,
      color,
      mark: None,
    }
  }
}
