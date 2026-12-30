use xrf_game_contract::{MovementAction, MovementLean, WeaponCommand};
use xrf_game_settings::GameBindingSettings;

use crate::input::game_binding_press::GameBindingPress;

/// Bindable action, called by its X-Ray name in `default_controls.ltx`, the settings file and the console's `bind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum GameAction {
  Forward,
  Back,
  StrafeLeft,
  StrafeRight,
  Jump,
  Crouch,
  Accel,
  SprintToggle,
  /// Lean left, X-Ray's `kL_LOOKOUT`.
  LeanLeft,
  /// Lean right, X-Ray's `kR_LOOKOUT`.
  LeanRight,
  /// Pickup of the item or search of the holder looked at, X-Ray's `kUSE`.
  Use,
  /// Drop of the item in hand, X-Ray's `kDROP`.
  Drop,
  /// Switch between walking and flight. X-Ray has no such action, so Call of Pripyat binds no key to it.
  Noclip,
  /// Screenshot, X-Ray's `kSCREENSHOT`, F12 in its trees.
  Screenshot,
  /// Quick save and quick load, X-Ray's `kQUICK_SAVE` and `kQUICK_LOAD`, F5 and F9 in its trees.
  QuickSave,
  QuickLoad,
  /// Pause and resume, X-Ray's `kPAUSE`, Pause in its trees.
  Pause,
  /// Firearm's trigger, active while held, X-Ray's `kWPN_FIRE`.
  Fire,
  /// Aiming down the sights while held, X-Ray's `kWPN_ZOOM`.
  Aim,
  /// Reload, X-Ray's `kWPN_RELOAD`.
  Reload,
  /// Reload with the next ammo type, X-Ray's `kWPN_NEXT`.
  NextAmmoType,
  /// Next and previous fire mode, X-Ray's `kWPN_FIREMODE_NEXT` and `kWPN_FIREMODE_PREV`.
  NextFireMode,
  PreviousFireMode,
  /// Draw or holster of the item of the slot whose definition names the action, X-Ray's `kWPN_1` to `kWPN_6`.
  Slot1,
  Slot2,
  Slot3,
  Slot4,
  Slot5,
  Slot6,
  /// Opening or closing of the inventory window, X-Ray's `kINVENTORY`.
  Inventory,
  /// Use of a quick slot's item, X-Ray's `kQUICK_USE_1` to `kQUICK_USE_4`.
  QuickUse1,
  QuickUse2,
  QuickUse3,
  QuickUse4,
}

impl GameAction {
  /// Every bound action.
  pub(crate) const ALL: [Self; 34] = [
    Self::Forward,
    Self::Back,
    Self::StrafeLeft,
    Self::StrafeRight,
    Self::Jump,
    Self::Crouch,
    Self::Accel,
    Self::SprintToggle,
    Self::LeanLeft,
    Self::LeanRight,
    Self::Use,
    Self::Drop,
    Self::Noclip,
    Self::Screenshot,
    Self::QuickSave,
    Self::QuickLoad,
    Self::Pause,
    Self::Fire,
    Self::Aim,
    Self::Reload,
    Self::NextAmmoType,
    Self::NextFireMode,
    Self::PreviousFireMode,
    Self::Slot1,
    Self::Slot2,
    Self::Slot3,
    Self::Slot4,
    Self::Slot5,
    Self::Slot6,
    Self::Inventory,
    Self::QuickUse1,
    Self::QuickUse2,
    Self::QuickUse3,
    Self::QuickUse4,
  ];

  /// Returns the X-Ray name.
  pub(crate) fn get_name(self) -> &'static str {
    match self {
      Self::Forward => "forward",
      Self::Back => "back",
      Self::StrafeLeft => "lstrafe",
      Self::StrafeRight => "rstrafe",
      Self::Jump => "jump",
      Self::Crouch => "crouch",
      Self::Accel => "accel",
      Self::SprintToggle => "sprint_toggle",
      Self::LeanLeft => "llookout",
      Self::LeanRight => "rlookout",
      Self::Use => "use",
      Self::Drop => "drop",
      Self::Noclip => "noclip",
      Self::Screenshot => "screenshot",
      Self::QuickSave => "quick_save",
      Self::QuickLoad => "quick_load",
      Self::Pause => "pause",
      Self::Fire => "wpn_fire",
      Self::Aim => "wpn_zoom",
      Self::Reload => "wpn_reload",
      Self::NextAmmoType => "wpn_next",
      Self::NextFireMode => "wpn_firemode_next",
      Self::PreviousFireMode => "wpn_firemode_prev",
      Self::Slot1 => "wpn_1",
      Self::Slot2 => "wpn_2",
      Self::Slot3 => "wpn_3",
      Self::Slot4 => "wpn_4",
      Self::Slot5 => "wpn_5",
      Self::Slot6 => "wpn_6",
      Self::Inventory => "inventory",
      Self::QuickUse1 => "quick_use_1",
      Self::QuickUse2 => "quick_use_2",
      Self::QuickUse3 => "quick_use_3",
      Self::QuickUse4 => "quick_use_4",
    }
  }

  /// Returns the completion hint.
  pub(crate) fn get_title(self) -> &'static str {
    match self {
      Self::Forward => "moves forward",
      Self::Back => "moves back",
      Self::StrafeLeft => "steps left",
      Self::StrafeRight => "steps right",
      Self::Jump => "jumps, or rises in flight",
      Self::Crouch => "crouches, or sinks in flight",
      Self::Accel => "walks while held, or boosts in flight",
      Self::SprintToggle => "turns sprinting on or off",
      Self::LeanLeft => "leans left from cover",
      Self::LeanRight => "leans right from cover",
      Self::Use => "takes the item looked at",
      Self::Drop => "drops the item in hand",
      Self::Noclip => "switches between walking and flight",
      Self::Screenshot => "takes a screenshot",
      Self::QuickSave => "saves the game as the next quick save",
      Self::QuickLoad => "loads the newest quick save",
      Self::Pause => "pauses or resumes the game",
      Self::Fire => "pulls the trigger while held",
      Self::Aim => "raises the sights while held",
      Self::Reload => "reloads the weapon in hand",
      Self::NextAmmoType => "reloads with the next ammo type carried",
      Self::NextFireMode => "turns the fire mode forward",
      Self::PreviousFireMode => "turns the fire mode back",
      Self::Slot1 => "takes the item of the slot for wpn_1 in hand or puts it away",
      Self::Slot2 => "takes the item of the slot for wpn_2 in hand or puts it away",
      Self::Slot3 => "takes the item of the slot for wpn_3 in hand or puts it away",
      Self::Slot4 => "takes the item of the slot for wpn_4 in hand or puts it away",
      Self::Slot5 => "takes the item of the slot for wpn_5 in hand or puts it away",
      Self::Slot6 => "takes the item of the slot for wpn_6 in hand or puts it away",
      Self::Inventory => "opens or closes the inventory window",
      Self::QuickUse1 => "uses what quick slot 1 names",
      Self::QuickUse2 => "uses what quick slot 2 names",
      Self::QuickUse3 => "uses what quick slot 3 names",
      Self::QuickUse4 => "uses what quick slot 4 names",
    }
  }

  /// Returns the action with the X-Ray `name`.
  pub(crate) fn of_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|action| action.get_name() == name.trim())
  }

  /// Returns the movement driven while the key is held, or `None` for other actions.
  pub(crate) fn get_movement(self) -> Option<MovementAction> {
    match self {
      Self::Forward => Some(MovementAction::Forward),
      Self::Back => Some(MovementAction::Back),
      Self::StrafeLeft => Some(MovementAction::Left),
      Self::StrafeRight => Some(MovementAction::Right),
      Self::Jump => Some(MovementAction::Up),
      Self::Crouch => Some(MovementAction::Down),
      Self::Accel => Some(MovementAction::Accel),
      Self::SprintToggle => Some(MovementAction::Sprint),
      Self::LeanLeft => Some(MovementAction::LeanLeft),
      Self::LeanRight => Some(MovementAction::LeanRight),
      _ => None,
    }
  }

  /// Returns the side a lean key leans to, or `None` for other actions.
  pub(crate) fn get_lean(self) -> Option<MovementLean> {
    match self {
      Self::LeanLeft => Some(MovementLean::Left),
      Self::LeanRight => Some(MovementLean::Right),
      _ => None,
    }
  }

  /// Returns whether a slot's definition may name the action to draw its item.
  pub(crate) fn is_slot(self) -> bool {
    matches!(
      self,
      Self::Slot1 | Self::Slot2 | Self::Slot3 | Self::Slot4 | Self::Slot5 | Self::Slot6
    )
  }

  /// Returns the press of a key going down or up, or `None` for held movements and for the slot actions, whose slots
  /// `GameSlotActions` gives.
  ///
  /// The trigger and the sights act on both; every other action acts on key down only.
  pub(crate) fn get_press(self, is_down: bool) -> Option<GameBindingPress> {
    let weapon = |command: WeaponCommand| Some(GameBindingPress::Weapon(command));

    match self {
      Self::Fire => weapon(WeaponCommand::Fire { is_down }),
      Self::Aim => weapon(WeaponCommand::Aim { is_down }),
      _ if !is_down => None,
      Self::Use => Some(GameBindingPress::Use),
      Self::Drop => Some(GameBindingPress::Drop),
      Self::Noclip => Some(GameBindingPress::Noclip),
      Self::Screenshot => Some(GameBindingPress::Screenshot),
      Self::QuickSave => Some(GameBindingPress::QuickSave),
      Self::QuickLoad => Some(GameBindingPress::QuickLoad),
      Self::Pause => Some(GameBindingPress::Pause),
      Self::Reload => weapon(WeaponCommand::Reload),
      Self::NextAmmoType => weapon(WeaponCommand::NextAmmoType),
      Self::NextFireMode => weapon(WeaponCommand::FireMode { is_next: true }),
      Self::PreviousFireMode => weapon(WeaponCommand::FireMode { is_next: false }),
      Self::Inventory => Some(GameBindingPress::Inventory),
      Self::QuickUse1 => Some(GameBindingPress::QuickUse(1)),
      Self::QuickUse2 => Some(GameBindingPress::QuickUse(2)),
      Self::QuickUse3 => Some(GameBindingPress::QuickUse(3)),
      Self::QuickUse4 => Some(GameBindingPress::QuickUse(4)),
      _ => None,
    }
  }

  /// Returns the player's key name in `bindings`, or `None` when the tree's binding applies.
  pub(crate) fn get_setting(self, bindings: &GameBindingSettings) -> Option<&str> {
    let setting: &Option<String> = match self {
      Self::Forward => &bindings.forward,
      Self::Back => &bindings.back,
      Self::StrafeLeft => &bindings.lstrafe,
      Self::StrafeRight => &bindings.rstrafe,
      Self::Jump => &bindings.jump,
      Self::Crouch => &bindings.crouch,
      Self::Accel => &bindings.accel,
      Self::SprintToggle => &bindings.sprint_toggle,
      Self::LeanLeft => &bindings.llookout,
      Self::LeanRight => &bindings.rlookout,
      Self::Use => &bindings.r#use,
      Self::Drop => &bindings.drop,
      Self::Noclip => &bindings.noclip,
      Self::Screenshot => &bindings.screenshot,
      Self::QuickSave => &bindings.quick_save,
      Self::QuickLoad => &bindings.quick_load,
      Self::Pause => &bindings.pause,
      Self::Fire => &bindings.wpn_fire,
      Self::Aim => &bindings.wpn_zoom,
      Self::Reload => &bindings.wpn_reload,
      Self::NextAmmoType => &bindings.wpn_next,
      Self::NextFireMode => &bindings.wpn_firemode_next,
      Self::PreviousFireMode => &bindings.wpn_firemode_prev,
      Self::Slot1 => &bindings.wpn_1,
      Self::Slot2 => &bindings.wpn_2,
      Self::Slot3 => &bindings.wpn_3,
      Self::Slot4 => &bindings.wpn_4,
      Self::Slot5 => &bindings.wpn_5,
      Self::Slot6 => &bindings.wpn_6,
      Self::Inventory => &bindings.inventory,
      Self::QuickUse1 => &bindings.quick_use_1,
      Self::QuickUse2 => &bindings.quick_use_2,
      Self::QuickUse3 => &bindings.quick_use_3,
      Self::QuickUse4 => &bindings.quick_use_4,
    };

    setting.as_deref()
  }
}
