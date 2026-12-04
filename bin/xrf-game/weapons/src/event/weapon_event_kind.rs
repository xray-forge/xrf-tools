/// What a firearm did that presentation sounds or shows and scripts may hear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponEventKind {
  /// Drawn (`sndShow`) and put away (`sndHide`).
  Show,
  Hide,
  /// A round fired: the pull's first, and whether it jammed the weapon (`sndShot` and its actor, first and misfire
  /// variants).
  Shot {
    is_first: bool,
    is_misfired: bool,
  },
  /// The trigger met an empty or jammed weapon (`sndEmptyClick`, `sndClickMisfire`).
  EmptyClick {
    is_misfired: bool,
  },
  /// A reload began: on an empty magazine, clearing a jam, or a double barrel loading one barrel (`sndReload` and its
  /// empty, misfire and single variants).
  Reload {
    is_empty: bool,
    is_misfired: bool,
    is_single: bool,
  },
  /// The fire mode switch (`sndSwitchMode`).
  SwitchMode,
  /// A shotgun's action opened, a cartridge added, the action closed (`sndOpen`, `sndAddCartridge`, `sndClose`).
  Open,
  AddCartridge,
  Close {
    is_empty: bool,
  },
}
