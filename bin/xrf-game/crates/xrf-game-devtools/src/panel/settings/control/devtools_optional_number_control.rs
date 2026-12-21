use xrf_setting_schema::SettingNumber;

use crate::panel::devtools_held_input::DevtoolsHeldInput;
use crate::panel::settings::control::devtools_number_control::DevtoolsNumberControl;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;

/// A setting's number that may be unset, as its slider and a box named by its none word beside it, ticked while unset.
/// The slider is greyed then, at the value unticking sets: the top of its recommended range, else its most, so a limit
/// put back starts at its loosest.
pub(crate) struct DevtoolsOptionalNumberControl<'a> {
  pub setting: &'a DevtoolsSetting,
  pub number: &'a SettingNumber,
  /// The number, or `None` while unset.
  pub value: Option<f32>,
  /// What the setting unset means.
  pub none: &'a str,
  /// Rail width in points.
  pub width: f32,
}

impl DevtoolsOptionalNumberControl<'_> {
  /// Draws it into `ui`, keeping in `held` the value its slider is held at. Returns the setting set, reset or unset.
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
