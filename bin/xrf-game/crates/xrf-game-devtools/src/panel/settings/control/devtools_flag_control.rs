use xrf_setting_schema::SettingValue;

use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;

/// Switch of a setting's flag, labelled with its current value.
pub(crate) struct DevtoolsFlagControl<'a> {
  pub setting: &'a DevtoolsSetting,
  pub is_on: bool,
}

impl DevtoolsFlagControl<'_> {
  /// Draws the switch into `ui` and returns the change when clicked.
  pub(crate) fn show(self, ui: &mut egui::Ui) -> Option<DevtoolsSettingChange> {
    let mut is_on: bool = self.is_on;

    ui.checkbox(&mut is_on, self.is_on.to_string())
      .changed()
      .then(|| self.setting.create_change(SettingValue::Flag(is_on)))
  }
}
