use xrf_game_contract::WeaponCommand;
use xrf_game_movement::MovementInput;

/// Request of a bound key.
///
/// The overlay takes the screenshot, quick save, quick load and pause first, so they work in tools mode and while
/// paused.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GameBindingPress {
  /// Actor movement held or released.
  Movement(MovementInput),
  /// Switch between walking and flying, on key down.
  Noclip,
  /// Pickup of the item or search of the holder looked at, on key down.
  Use,
  /// Drop of the item in hand, on key down.
  Drop,
  /// Draw of the item of the next of the slots, by name, or its holster, on key down.
  Slots(Vec<String>),
  /// Opening or closing of the inventory window, on key down.
  Inventory,
  /// Use of the quick slot's item, numbered from 1, on key down.
  QuickUse(u8),
  /// Command to the firearm in hand: the trigger and the sights on key down and up, the rest on key down.
  Weapon(WeaponCommand),
  /// Screenshot on key down.
  Screenshot,
  /// Quick save and quick load on key down.
  QuickSave,
  QuickLoad,
  /// Pause or resume on key down.
  Pause,
}
