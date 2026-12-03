use std::collections::HashMap;

use xrf_game_movement::{MovementCommand, MovementInput, MovementInputKind};
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};
use xrf_game_settings::{GameBindingSettings, GameInputSettings};

use crate::input::game_action::GameAction;
use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_controls::GameControls;
use crate::input::game_key_names::GameKeyNames;

/// Key bindings turning platform events into commands: the player's (`input.bindings`, `input.bindings_secondary`) over
/// the tree's (`GameControls`). Keys bind by scancode, so layouts never move them; the mouse turns presentation's
/// control rotation (`GameControlRotation`), not a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameBindings {
  keys: HashMap<PlatformScancode, GameAction>,
  /// Whether lean keys toggle (`input.lookout_toggle`).
  is_lookout_toggled: bool,
}

impl Default for GameBindings {
  /// Creates Call of Pripyat's controls with nothing rebound.
  fn default() -> Self {
    Self::new(&GameControls::default(), &GameInputSettings::default())
  }
}

impl GameBindings {
  /// Creates bindings from the tree's `controls` with `input`'s keys over them; unknown key names are logged and the
  /// tree's binding stands.
  pub fn new(controls: &GameControls, input: &GameInputSettings) -> Self {
    let mut keys: HashMap<PlatformScancode, GameAction> = HashMap::new();

    for action in GameAction::ALL {
      let primary: Option<PlatformScancode> =
        Self::find_bound(action, &input.bindings).or_else(|| controls.get_primary(action));
      let secondary: Option<PlatformScancode> =
        Self::find_bound(action, &input.bindings_secondary).or_else(|| controls.get_secondary(action));

      for key in primary.into_iter().chain(secondary) {
        keys.insert(key, action);
      }
    }

    Self {
      keys,
      is_lookout_toggled: input.lookout_toggle,
    }
  }

  /// Parses a key name, SDL's (`Left Shift`) or X-Ray's (`kLSHIFT`).
  pub fn find_key(name: &str) -> Option<PlatformScancode> {
    PlatformScancode::from_name(name)
      .or_else(|| GameKeyNames::to_sdl(name).and_then(|sdl| PlatformScancode::from_name(&sdl)))
  }

  /// Returns what `event` asks by the bindings: a held or released movement, a lean toggled on key down where lean keys
  /// toggle, or a one-shot action on key down (mode switch, screenshot). Repeats are not presses; losing focus releases
  /// every action, since its releases never arrive.
  pub(crate) fn read(&self, event: &PlatformEvent) -> Option<GameBindingPress> {
    let kind: MovementInputKind = match &event.kind {
      PlatformEventKind::Key {
        scancode,
        is_down,
        is_repeat: false,
      } => {
        let action: GameAction = *self.keys.get(scancode)?;

        if self.is_lookout_toggled
          && let Some(lean) = action.get_lean()
        {
          return is_down.then_some(GameBindingPress::Movement(MovementCommand::Input(MovementInput {
            at: event.at,
            kind: MovementInputKind::ToggleLean(lean),
          })));
        }

        match action.get_movement() {
          Some(movement) => MovementInputKind::Action {
            action: movement,
            is_pressed: *is_down,
          },
          None if *is_down => return action.get_press(),
          None => return None,
        }
      }
      PlatformEventKind::Focused { is_focused: false } => MovementInputKind::ReleaseAll,
      _ => return None,
    };

    Some(GameBindingPress::Movement(MovementCommand::Input(MovementInput {
      at: event.at,
      kind,
    })))
  }

  /// Returns the player's key for `action` in `bindings`; `None` when unbound or unknown, which is logged.
  fn find_bound(action: GameAction, bindings: &GameBindingSettings) -> Option<PlatformScancode> {
    let name: &str = action.get_setting(bindings)?;
    let key: Option<PlatformScancode> = Self::find_key(name);

    if key.is_none() {
      log::warn!(
        "Binding {} to '{name}' left out: no key is named so; the tree's binding stands",
        action.get_name()
      );
    }

    key
  }
}
