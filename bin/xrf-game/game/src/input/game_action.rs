use xrf_game_movement::{MovementAction, MovementCommand, MovementLean};
use xrf_game_settings::GameBindingSettings;

use crate::input::game_binding_press::GameBindingPress;

/// Bindable action by its X-Ray name, as `default_controls.ltx`, the settings file and the console's `bind` name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GameAction {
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
  /// Take the item looked at, X-Ray's `kUSE`.
  Use,
  /// Drop the item in hand, X-Ray's `kDROP`.
  Drop,
  /// Switch between walking and flight, the game's own, unbound in Call of Pripyat.
  Noclip,
  /// Screenshot, X-Ray's `kSCREENSHOT`, bound to F12 in its trees.
  Screenshot,
}

impl GameAction {
  /// Every bound action.
  pub const ALL: [Self; 14] = [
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
  ];

  /// Returns the X-Ray name.
  pub fn get_name(self) -> &'static str {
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
    }
  }

  /// Returns the completion hint.
  pub fn get_title(self) -> &'static str {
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
    }
  }

  /// Parses the X-Ray `name` of a bound action.
  pub fn of_name(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|action| action.get_name() == name.trim())
  }

  /// Returns the movement driven while held, `None` for one-shot actions.
  pub fn get_movement(self) -> Option<MovementAction> {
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
      Self::Use | Self::Drop | Self::Noclip | Self::Screenshot => None,
    }
  }

  /// Returns the side a lean key leans to, `None` for other actions.
  pub fn get_lean(self) -> Option<MovementLean> {
    match self {
      Self::LeanLeft => Some(MovementLean::Left),
      Self::LeanRight => Some(MovementLean::Right),
      _ => None,
    }
  }

  /// Returns the one-shot ask on key down, `None` for held movements.
  pub(crate) fn get_press(self) -> Option<GameBindingPress> {
    match self {
      Self::Use => Some(GameBindingPress::Use),
      Self::Drop => Some(GameBindingPress::Drop),
      Self::Noclip => Some(GameBindingPress::Movement(MovementCommand::ToggleMode)),
      Self::Screenshot => Some(GameBindingPress::Screenshot),
      _ => None,
    }
  }

  /// Returns the player's SDL key name in `bindings`, `None` when the tree's binding stands.
  pub fn get_setting(self, bindings: &GameBindingSettings) -> Option<&str> {
    match self {
      Self::Forward => bindings.forward.as_deref(),
      Self::Back => bindings.back.as_deref(),
      Self::StrafeLeft => bindings.lstrafe.as_deref(),
      Self::StrafeRight => bindings.rstrafe.as_deref(),
      Self::Jump => bindings.jump.as_deref(),
      Self::Crouch => bindings.crouch.as_deref(),
      Self::Accel => bindings.accel.as_deref(),
      Self::SprintToggle => bindings.sprint_toggle.as_deref(),
      Self::LeanLeft => bindings.llookout.as_deref(),
      Self::LeanRight => bindings.rlookout.as_deref(),
      Self::Use => bindings.r#use.as_deref(),
      Self::Drop => bindings.drop.as_deref(),
      Self::Noclip => bindings.noclip.as_deref(),
      Self::Screenshot => bindings.screenshot.as_deref(),
    }
  }
}
