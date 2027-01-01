use xrf_collections::HashMap;
use xrf_game_contract::MovementInputKind;
use xrf_game_movement::MovementInput;
use xrf_game_platform::{PlatformEvent, PlatformEventKind};
use xrf_game_settings::{GameBindingSettings, GameInputSettings};

use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_bound_action::GameBoundAction;
use crate::input::game_controls::GameControls;
use crate::input::game_input_action::GameInputAction;
use crate::input::game_input_actions::GameInputActions;
use crate::input::game_input_key::GameInputKey;

/// Key bindings that turn platform events into commands.
///
/// The player's keys (`input.bindings`, `input.bindings_secondary`) override the tree's (`GameControls`). Keys bind by
/// scancode, so a keyboard layout never moves them. Mouse motion is not a command: it turns the control rotation
/// (`GameControlRotation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameBindings {
  keys: HashMap<GameInputKey, GameBoundAction>,
  /// Whether the lean keys toggle (`input.lookout_toggle`).
  is_lookout_toggled: bool,
}

impl Default for GameBindings {
  /// Creates Call of Pripyat's bindings, in a game whose definitions declare no action.
  fn default() -> Self {
    Self::new(
      &GameControls::default(),
      &GameInputActions::default(),
      &GameInputSettings::default(),
    )
  }
}

impl GameBindings {
  /// Creates bindings of `actions` from the tree's `controls`, overridden by `input`'s keys: a key of the player's does
  /// their action, whatever the tree has on it. Unknown names of keys are logged and ignored, and unknown actions
  /// ignored.
  pub(crate) fn new(controls: &GameControls, actions: &GameInputActions, input: &GameInputSettings) -> Self {
    let mut keys: HashMap<GameInputKey, GameBoundAction> = HashMap::new();

    let mut players: Vec<(GameInputKey, GameBoundAction)> = Vec::new();

    for (name, action) in actions.list() {
      for (bound, tree) in [
        (Self::find_bound(name, &input.bindings), controls.get_primary(name)),
        (
          Self::find_bound(name, &input.bindings_secondary),
          controls.get_secondary(name),
        ),
      ] {
        if let Some(key) = bound {
          players.push((key, action.clone()));
        } else if let Some(key) = tree {
          keys.insert(key, action.clone());
        }
      }
    }

    keys.extend(players);

    Self {
      keys,
      is_lookout_toggled: input.lookout_toggle,
    }
  }

  /// Parses an SDL key name (`Left Shift`), an X-Ray one (`kLSHIFT`) or an X-Ray mouse button (`mouse1`).
  pub(crate) fn find_key(name: &str) -> Option<GameInputKey> {
    GameInputKey::of_name(name)
  }

  /// Returns the request of `event` under the bindings, ignoring key repeats.
  ///
  /// Lean keys toggle on key down when so configured. Losing focus releases every movement, since the key releases
  /// never arrive.
  pub(crate) fn read(&self, event: &PlatformEvent) -> Option<GameBindingPress> {
    let (key, is_down): (GameInputKey, bool) = match &event.kind {
      PlatformEventKind::Key {
        scancode,
        is_down,
        is_repeat: false,
      } => (GameInputKey::Key(*scancode), *is_down),
      PlatformEventKind::MouseButton { button, is_down, .. } => (GameInputKey::Mouse(*button), *is_down),
      PlatformEventKind::Focused { is_focused: false } => {
        return Some(Self::create_movement(event, MovementInputKind::ReleaseAll));
      }
      _ => return None,
    };
    let action: GameInputAction = match self.keys.get(&key)? {
      GameBoundAction::BuiltIn(action) => *action,
      GameBoundAction::Slots(slots) => return is_down.then(|| GameBindingPress::Slots(slots.clone())),
    };

    if self.is_lookout_toggled
      && let Some(lean) = action.get_lean()
    {
      return is_down.then(|| Self::create_movement(event, MovementInputKind::ToggleLean(lean)));
    }

    match action.get_movement() {
      Some(movement) => Some(Self::create_movement(
        event,
        MovementInputKind::Action {
          action: movement,
          is_pressed: is_down,
        },
      )),
      None => action.get_press(is_down),
    }
  }

  fn create_movement(event: &PlatformEvent, kind: MovementInputKind) -> GameBindingPress {
    GameBindingPress::Movement(MovementInput { at: event.at, kind })
  }

  /// Returns the player's key for `action` in `bindings`, or `None` when it is unbound or unknown, which is logged.
  fn find_bound(action: &str, bindings: &GameBindingSettings) -> Option<GameInputKey> {
    let name: &str = bindings.get(action)?;
    let key: Option<GameInputKey> = Self::find_key(name);

    if key.is_none() {
      log::warn!("Binding {action} to '{name}' left out: no key is named so; the tree's binding stands");
    }

    key
  }
}
