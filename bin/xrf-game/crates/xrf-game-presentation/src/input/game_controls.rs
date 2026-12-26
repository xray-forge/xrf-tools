use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_config::{ConfigIssue, ConfigIssues, Severity};
use xrf_game_platform::{PlatformMouseButton, PlatformScancode};
use xrf_ltx_project::LtxProject;
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::input::game_action::GameAction;
use crate::input::game_input_key::GameInputKey;

/// Controls of the tree from `configs\default_controls.ltx`: the main and secondary key of each action (`bind`,
/// `bind_sec`).
///
/// `GameBindings` overrides them with the player's settings (`GameInputSettings`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameControls {
  primary: BTreeMap<GameAction, GameInputKey>,
  secondary: BTreeMap<GameAction, GameInputKey>,
}

impl Default for GameControls {
  /// Creates Call of Pripyat's controls, with N for the game's own `noclip`.
  ///
  /// - Movement: W, S, A, D for `forward`, `back`, `lstrafe`, `rstrafe`; Space `jump`; Left Ctrl `crouch`; Left Shift
  ///   `accel`; X `sprint_toggle`; Q, E for `llookout`, `rlookout`.
  /// - Weapons: left and right mouse buttons for `wpn_fire` and `wpn_zoom`; R `wpn_reload`; Y `wpn_next`; 0 and 9 for
  ///   `wpn_firemode_next` and `wpn_firemode_prev`; 1 to 6 for `wpn_1` to `wpn_6`.
  /// - Items: F `use`; G `drop`; I `inventory`; F1 to F4 for `quick_use_1` to `quick_use_4`.
  /// - Game: F12 `screenshot`; F5 and F9 for `quick_save` and `quick_load`; Pause `pause`.
  fn default() -> Self {
    let key = |action: GameAction, scancode: PlatformScancode| (action, GameInputKey::Key(scancode));

    Self {
      primary: BTreeMap::from([
        key(GameAction::Forward, PlatformScancode::W),
        key(GameAction::Back, PlatformScancode::S),
        key(GameAction::StrafeLeft, PlatformScancode::A),
        key(GameAction::StrafeRight, PlatformScancode::D),
        key(GameAction::Jump, PlatformScancode::SPACE),
        key(GameAction::Crouch, PlatformScancode::LEFT_CONTROL),
        key(GameAction::Accel, PlatformScancode::LEFT_SHIFT),
        key(GameAction::SprintToggle, PlatformScancode::X),
        key(GameAction::LeanLeft, PlatformScancode::Q),
        key(GameAction::LeanRight, PlatformScancode::E),
        key(GameAction::Use, PlatformScancode::F),
        key(GameAction::Drop, PlatformScancode::G),
        key(GameAction::Screenshot, PlatformScancode::F12),
        key(GameAction::QuickSave, PlatformScancode::F5),
        key(GameAction::QuickLoad, PlatformScancode::F9),
        key(GameAction::Pause, PlatformScancode::PAUSE),
        key(GameAction::Noclip, Self::NOCLIP),
        (GameAction::Fire, GameInputKey::Mouse(PlatformMouseButton::Left)),
        (GameAction::Aim, GameInputKey::Mouse(PlatformMouseButton::Right)),
        key(GameAction::Reload, PlatformScancode::R),
        key(GameAction::NextAmmoType, PlatformScancode::Y),
        key(GameAction::NextFireMode, PlatformScancode::DIGIT_0),
        key(GameAction::PreviousFireMode, PlatformScancode::DIGIT_9),
        key(GameAction::Slot1, PlatformScancode::DIGIT_1),
        key(GameAction::Slot2, PlatformScancode::DIGIT_2),
        key(GameAction::Slot3, PlatformScancode::DIGIT_3),
        key(GameAction::Slot4, PlatformScancode::DIGIT_4),
        key(GameAction::Slot5, PlatformScancode::DIGIT_5),
        key(GameAction::Slot6, PlatformScancode::DIGIT_6),
        key(GameAction::Inventory, PlatformScancode::I),
        key(GameAction::QuickUse1, PlatformScancode::F1),
        key(GameAction::QuickUse2, PlatformScancode::F2),
        key(GameAction::QuickUse3, PlatformScancode::F3),
        key(GameAction::QuickUse4, PlatformScancode::F4),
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

  /// Reads the tree's `default_controls.ltx` from `project`, or Call of Pripyat's when absent.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree's file cannot be read.
  pub(crate) fn of_project(project: &LtxProject, issues: &mut ConfigIssues) -> XrfResult<Self> {
    let logical: XrayLogicalPath = project.config_path(Self::FILE)?;
    let search: &XraySearch = project.search();

    if search.find(logical.as_str())?.is_none() {
      log::info!("The tree holds no {}; the controls are Call of Pripyat's", Self::FILE);

      return Ok(Self::default());
    }

    let bytes: Vec<u8> = search.read(logical.as_str())?;

    Ok(Self::read(&String::from_utf8_lossy(&bytes), issues))
  }

  /// Reads controls from the `text` of `default_controls.ltx`, taking `bind` and `bind_sec` of known actions and
  /// ignoring other lines.
  ///
  /// An unknown key is added to `issues` and leaves the action unbound. `noclip` gets its default key unless the text
  /// binds it.
  pub(crate) fn read(text: &str, issues: &mut ConfigIssues) -> Self {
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
      let Some(bound) = GameInputKey::of_name(key) else {
        issues.push(ConfigIssue {
          file: String::from(Self::FILE),
          section: None,
          key: Some(String::from(*verb)),
          message: format!("binds {} to '{key}', which is no key the game reads", action.get_name()),
          severity: Severity::Failure,
        });
        continue;
      };

      if is_secondary {
        controls.secondary.insert(action, bound);
      } else {
        controls.primary.insert(action, bound);
      }
    }

    controls
      .primary
      .entry(GameAction::Noclip)
      .or_insert(GameInputKey::Key(Self::NOCLIP));
    controls
  }

  /// Returns the tree's main key for `action`.
  pub(crate) fn get_primary(&self, action: GameAction) -> Option<GameInputKey> {
    self.primary.get(&action).copied()
  }

  /// Returns the tree's secondary key for `action`.
  pub(crate) fn get_secondary(&self, action: GameAction) -> Option<GameInputKey> {
    self.secondary.get(&action).copied()
  }
}
