use xrf_game_contract::WeaponCommand;
use xrf_game_movement::MovementInput;

/// Ask of a bound key: actor movement input, the noclip toggle, an inventory ask resolved against the latest inventory
/// model, a weapon command, or a screenshot, quick save, quick load or pause the overlay takes first so it works in
/// tools mode and paused.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GameBindingPress {
  /// Actor movement held or released.
  Movement(MovementInput),
  /// Switch between walking and flying, on key down.
  Noclip,
  /// Take the item looked at, on key down.
  Use,
  /// Drop the item in hand, on key down.
  Drop,
  /// Take the slot's item in hand or put it away, on key down.
  Slot(u8),
  /// Open or close the inventory window, on key down.
  Inventory,
  /// Use what the quick slot, numbered from 1, names, on key down.
  QuickUse(u8),
  /// Ask of the firearm in hand: the trigger and the sights on key down and up, the rest on key down.
  Weapon(WeaponCommand),
  /// Screenshot on key down.
  Screenshot,
  /// Quick save and quick load on key down.
  QuickSave,
  QuickLoad,
  /// Pause or resume on key down.
  Pause,
}

impl GameBindingPress {
  /// Returns the movement input, if any.
  pub(crate) fn into_movement(self) -> Option<MovementInput> {
    match self {
      Self::Movement(input) => Some(input),
      Self::Noclip
      | Self::Use
      | Self::Drop
      | Self::Slot(_)
      | Self::QuickUse(_)
      | Self::Inventory
      | Self::Weapon(_)
      | Self::Screenshot
      | Self::QuickSave
      | Self::QuickLoad
      | Self::Pause => None,
    }
  }

  /// Returns the weapon command, if any.
  pub(crate) fn into_weapon(self) -> Option<WeaponCommand> {
    match self {
      Self::Weapon(command) => Some(command),
      Self::Movement(_)
      | Self::Noclip
      | Self::Use
      | Self::Drop
      | Self::Slot(_)
      | Self::QuickUse(_)
      | Self::Inventory
      | Self::Screenshot
      | Self::QuickSave
      | Self::QuickLoad
      | Self::Pause => None,
    }
  }
}
