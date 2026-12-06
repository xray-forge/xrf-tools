use std::collections::BTreeSet;

use crate::game_settings_group::GameSettingsGroup;

/// Settings changed since the last take, by group, so each game part applies only what it reads; the window applies
/// none until reopened.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameSettingsChanges {
  groups: BTreeSet<GameSettingsGroup>,
}

impl GameSettingsChanges {
  pub(crate) fn insert(&mut self, group: GameSettingsGroup) {
    self.groups.insert(group);
  }

  /// Returns whether a setting of `group` changed.
  pub fn has(&self, group: GameSettingsGroup) -> bool {
    self.groups.contains(&group)
  }

  /// Returns whether a setting of any of `groups` changed.
  pub fn has_any(&self, groups: &[GameSettingsGroup]) -> bool {
    groups.iter().any(|group| self.has(*group))
  }

  pub fn is_empty(&self) -> bool {
    self.groups.is_empty()
  }
}
