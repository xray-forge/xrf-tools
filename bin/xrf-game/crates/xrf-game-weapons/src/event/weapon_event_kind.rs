/// Action of a weapon, for sounds, presentation and script callbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponEventKind {
  /// Weapon drawn (`sndShow`), or put away for `Hide` (`sndHide`).
  Show,
  Hide,
  /// Round fired (`sndShot` and its first, misfire and actor variants).
  Shot {
    is_first: bool,
    is_misfired: bool,
    /// Whether a part of the weapon, fitted or built in, suppressed it.
    is_suppressed: bool,
    /// Rounds left in the magazine after it.
    rounds: u16,
  },
  /// Trigger pulled on an empty or jammed weapon (`sndEmptyClick`, `sndClickMisfire`).
  EmptyClick {
    is_misfired: bool,
  },
  /// Reload started (`sndReload` and its empty, misfire and one-round variants).
  Reload {
    is_empty: bool,
    is_misfired: bool,
    /// Whether one round alone goes in, which the hud has a motion for.
    is_single: bool,
  },
  /// Fire mode switched (`sndSwitchMode`).
  SwitchMode,
  /// Second attack taken up, or the weapon's own again (`sndSwitch`).
  SwitchAttack,
  /// Weapon that loads one round at a time opened, cartridge added or action closed (`sndOpen`, `sndAddCartridge`,
  /// `sndClose`).
  Open,
  AddCartridge,
  Close {
    is_empty: bool,
  },
  /// Weapon readied for a throw, as a grenade whose pin is pulled (`sndCheckout`).
  ThrowStart,
  /// Strike landed, whether or not it hit anybody.
  Strike,
}
