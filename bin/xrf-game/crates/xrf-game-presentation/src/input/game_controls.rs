use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_config::{ConfigIssue, ConfigIssues, Severity};
use xrf_game_platform::{PlatformMouseButton, PlatformScancode};
use xrf_ltx_project::LtxProject;
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::input::game_input_action::GameInputAction;
use crate::input::game_input_actions::GameInputActions;
use crate::input::game_input_key::GameInputKey;

/// Controls of the tree from `configs\default_controls.ltx`: the main and secondary key of each action (`bind`,
/// `bind_sec`), by its name.
///
/// `GameBindings` overrides them with the player's settings (`GameInputSettings`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameControls {
  primary: BTreeMap<String, GameInputKey>,
  secondary: BTreeMap<String, GameInputKey>,
}

impl Default for GameControls {
  /// Creates Call of Pripyat's controls, with N for the game's own `noclip`.
  ///
  /// - Movement: W, S, A, D for `forward`, `back`, `lstrafe`, `rstrafe`; Space `jump`; Left Ctrl `crouch`; Left Shift
  ///   `accel`; X `sprint_toggle`; Q, E for `llookout`, `rlookout`.
  /// - Weapons: left and right mouse buttons for `wpn_fire` and `wpn_zoom`; R `wpn_reload`; Y `wpn_next`; V
  ///   `wpn_func`; 0 and 9 for `wpn_firemode_next` and `wpn_firemode_prev`; 1 to 6 for `wpn_1` to `wpn_6`.
  /// - Items: F `use`; G `drop`; I `inventory`; F1 to F4 for `quick_use_1` to `quick_use_4`.
  /// - Game: F12 `screenshot`; F5 and F9 for `quick_save` and `quick_load`; Pause `pause`.
  fn default() -> Self {
    let key = |action: &str, scancode: PlatformScancode| (String::from(action), GameInputKey::Key(scancode));
    let mouse = |action: &str, button: PlatformMouseButton| (String::from(action), GameInputKey::Mouse(button));

    Self {
      primary: BTreeMap::from([
        key("forward", PlatformScancode::W),
        key("back", PlatformScancode::S),
        key("lstrafe", PlatformScancode::A),
        key("rstrafe", PlatformScancode::D),
        key("jump", PlatformScancode::SPACE),
        key("crouch", PlatformScancode::LEFT_CONTROL),
        key("accel", PlatformScancode::LEFT_SHIFT),
        key("sprint_toggle", PlatformScancode::X),
        key("llookout", PlatformScancode::Q),
        key("rlookout", PlatformScancode::E),
        key("use", PlatformScancode::F),
        key("drop", PlatformScancode::G),
        key("screenshot", PlatformScancode::F12),
        key("quick_save", PlatformScancode::F5),
        key("quick_load", PlatformScancode::F9),
        key("pause", PlatformScancode::PAUSE),
        key("noclip", Self::NOCLIP),
        mouse("wpn_fire", PlatformMouseButton::Left),
        mouse("wpn_zoom", PlatformMouseButton::Right),
        key("wpn_reload", PlatformScancode::R),
        key("wpn_next", PlatformScancode::Y),
        key("wpn_func", PlatformScancode::V),
        key("wpn_firemode_next", PlatformScancode::DIGIT_0),
        key("wpn_firemode_prev", PlatformScancode::DIGIT_9),
        key("wpn_1", PlatformScancode::DIGIT_1),
        key("wpn_2", PlatformScancode::DIGIT_2),
        key("wpn_3", PlatformScancode::DIGIT_3),
        key("wpn_4", PlatformScancode::DIGIT_4),
        key("wpn_5", PlatformScancode::DIGIT_5),
        key("wpn_6", PlatformScancode::DIGIT_6),
        key("inventory", PlatformScancode::I),
        key("quick_use_1", PlatformScancode::F1),
        key("quick_use_2", PlatformScancode::F2),
        key("quick_use_3", PlatformScancode::F3),
        key("quick_use_4", PlatformScancode::F4),
      ]),
      secondary: BTreeMap::new(),
    }
  }
}

impl GameControls {
  /// Path of the controls file under `configs`.
  pub(crate) const FILE: &'static str = "default_controls.ltx";

  /// Default key of `noclip`, which no X-Ray tree binds.
  const NOCLIP: PlatformScancode = PlatformScancode::N;

  /// Reads the keys of `actions` in the tree's `default_controls.ltx` from `project`, or Call of Pripyat's when absent.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree's file cannot be read.
  pub(crate) fn of_project(
    project: &LtxProject,
    actions: &GameInputActions,
    issues: &mut ConfigIssues,
  ) -> XrfResult<Self> {
    let logical: XrayLogicalPath = project.config_path(Self::FILE)?;
    let search: &XraySearch = project.search();

    if search.find(logical.as_str())?.is_none() {
      log::info!("The tree holds no {}; the controls are Call of Pripyat's", Self::FILE);

      return Ok(Self::default());
    }

    let bytes: Vec<u8> = search.read(logical.as_str())?;

    Ok(Self::read(&String::from_utf8_lossy(&bytes), actions, issues))
  }

  /// Reads controls from the `text` of `default_controls.ltx`, taking `bind` and `bind_sec` of `actions` and ignoring
  /// other lines.
  ///
  /// An unknown key is added to `issues` and leaves the action unbound. `noclip` gets its default key unless the text
  /// binds it.
  pub(crate) fn read(text: &str, actions: &GameInputActions, issues: &mut ConfigIssues) -> Self {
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

      if actions.find(action).is_none() {
        continue;
      }

      let Some(bound) = GameInputKey::of_name(key) else {
        issues.push(ConfigIssue {
          file: String::from(Self::FILE),
          section: None,
          key: Some(String::from(*verb)),
          message: format!("binds {action} to '{key}', which is no key the game reads"),
          severity: Severity::Failure,
        });
        continue;
      };

      if is_secondary {
        controls.secondary.insert(String::from(*action), bound);
      } else {
        controls.primary.insert(String::from(*action), bound);
      }
    }

    controls
      .primary
      .entry(String::from(GameInputAction::Noclip.get_name()))
      .or_insert(GameInputKey::Key(Self::NOCLIP));
    controls
  }

  /// Returns the tree's main key for `action`.
  pub(crate) fn get_primary(&self, action: &str) -> Option<GameInputKey> {
    self.primary.get(action).copied()
  }

  /// Returns the tree's secondary key for `action`.
  pub(crate) fn get_secondary(&self, action: &str) -> Option<GameInputKey> {
    self.secondary.get(action).copied()
  }
}
