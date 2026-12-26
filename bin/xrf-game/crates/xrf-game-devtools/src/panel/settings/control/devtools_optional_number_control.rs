use xrf_setting_schema::SettingNumber;

use crate::panel::devtools_held_input::DevtoolsHeldInput;
use crate::panel::settings::control::devtools_number_control::DevtoolsNumberControl;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;

/// Control of a number setting that may be unset: a slider, and a checkbox labelled with the none word, ticked while
/// unset.
///
/// While unset, the greyed slider shows the value that unticking sets: the top of the recommended range, else the
/// maximum, so a limit starts at its loosest.
pub(crate) struct DevtoolsOptionalNumberControl<'a> {
  pub setting: &'a DevtoolsSetting,
  pub number: &'a SettingNumber,
  /// Number set; `None` while unset.
  pub value: Option<f32>,
  /// Word for the unset state.
  pub none: &'a str,
  /// Rail width in points.
  pub width: f32,
}

impl DevtoolsOptionalNumberControl<'_> {
  /// Draws the control into `ui`, keeping the slider's value in `held` while in use. Returns the setting set, reset or
  /// unset.
  pub(crate) fn show(self, ui: &mut egui::Ui, held: &mut DevtoolsHeldInput<f32>) -> Option<DevtoolsSettingChange> {
    let Self {
      setting,
      number,
      value,
      none,
      width,
    } = self;
    let loosest: f32 = number.recommended.map_or(number.max, |[_, top]| top);
    let slider: DevtoolsNumberControl<'_> = DevtoolsNumberControl {
      setting,
      number,
      value: value.unwrap_or(loosest),
      width,
    };

    ui.horizontal(|ui| {
      let slid: Option<DevtoolsSettingChange> = ui.add_enabled_ui(value.is_some(), |ui| slider.show(ui, held)).inner;
      let mut is_unset: bool = value.is_none();

      if !ui.checkbox(&mut is_unset, none).changed() {
        return slid;
      }

      Some(if is_unset {
        setting.create_unset()
      } else {
        setting.create_change(DevtoolsNumberControl::create_value(number, loosest))
      })
    })
    .inner
  }
}
