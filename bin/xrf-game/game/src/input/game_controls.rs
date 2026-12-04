use std::collections::BTreeMap;

use xrf_game_config::{ConfigIssue, ConfigIssues};
use xrf_game_platform::PlatformScancode;

use crate::input::game_action::GameAction;
use crate::input::game_key_names::GameKeyNames;

/// Tree's own controls from `configs\default_controls.ltx`: main and secondary keys per action (`bind`, `bind_sec`,
/// X-Ray key names), so mod controls apply. `GameBindings` lays the player's settings (`GameInputSettings`) over them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameControls {
  primary: BTreeMap<GameAction, PlatformScancode>,
  secondary: BTreeMap<GameAction, PlatformScancode>,
}

impl Default for GameControls {
  /// Creates Call of Pripyat's controls: W, S, A, D for `forward`, `back`, `lstrafe`, `rstrafe`; Space `jump`; Left
  /// Ctrl `crouch`; Left Shift `accel`; X `sprint_toggle`; Q, E for `llookout`, `rlookout`; F12 `screenshot`; and N for
  /// the game's `noclip`.
  fn default() -> Self {
    Self {
      primary: BTreeMap::from([
        (GameAction::Forward, PlatformScancode::W),
        (GameAction::Back, PlatformScancode::S),
        (GameAction::StrafeLeft, PlatformScancode::A),
        (GameAction::StrafeRight, PlatformScancode::D),
        (GameAction::Jump, PlatformScancode::SPACE),
        (GameAction::Crouch, PlatformScancode::LEFT_CONTROL),
        (GameAction::Accel, PlatformScancode::LEFT_SHIFT),
        (GameAction::SprintToggle, PlatformScancode::X),
        (GameAction::LeanLeft, PlatformScancode::Q),
        (GameAction::LeanRight, PlatformScancode::E),
        (GameAction::Use, PlatformScancode::F),
        (GameAction::Drop, PlatformScancode::G),
        (GameAction::Screenshot, PlatformScancode::F12),
        (GameAction::Noclip, Self::NOCLIP),
      ]),
      secondary: BTreeMap::new(),
    }
  }
}

impl GameControls {
  /// Controls file path under `configs`.
  pub const FILE: &'static str = "default_controls.ltx";

  /// Default `noclip` key, since no X-Ray tree binds one.
  const NOCLIP: PlatformScancode = PlatformScancode::N;

  /// Reads controls from `default_controls.ltx` `text` as X-Ray's console runs it: `bind` and `bind_sec` of bound
  /// actions set keys, and other lines are ignored. Unreadable keys become issues in `issues`, leaving the action
  /// unbound.
  pub fn read(text: &str, issues: &mut ConfigIssues) -> Self {
    let mut controls: Self = Self {
      primary: BTreeMap::new(),
      secondary: BTreeMap::new(),
    };

    for line in text.lines() {
      let command: &str = line.split(';').next().unwrap_or_default();
      let words: Vec<&str> = command.split_whitespace().collect();
      let [verb, action, key, ..] = words.as_slice() else {
        continue;
      };
      let is_secondary: bool = match *verb {
        "bind" => false,
        "bind_sec" => true,
        _ => continue,
      };
      let Some(action) = GameAction::of_name(action) else {
        continue;
      };
      let Some(scancode) = GameKeyNames::to_sdl(key).and_then(|name| PlatformScancode::from_name(&name)) else {
        issues.push(ConfigIssue {
          file: String::from(Self::FILE),
          section: None,
          key: Some(String::from(*verb)),
          message: format!("binds {} to '{key}', which is no key the game reads", action.get_name()),
        });
        continue;
      };

      if is_secondary {
        controls.secondary.insert(action, scancode);
      } else {
        controls.primary.insert(action, scancode);
      }
    }

    controls.primary.entry(GameAction::Noclip).or_insert(Self::NOCLIP);
    controls
  }

  /// Returns the tree's main key for `action`.
  pub fn get_primary(&self, action: GameAction) -> Option<PlatformScancode> {
    self.primary.get(&action).copied()
  }

  /// Returns the tree's secondary key for `action`.
  pub fn get_secondary(&self, action: GameAction) -> Option<PlatformScancode> {
    self.secondary.get(&action).copied()
  }
}
