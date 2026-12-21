use xrf_setting_schema::{SettingNumber, SettingValue};

use crate::panel::devtools_held_input::DevtoolsHeldInput;
use crate::panel::devtools_slider::DevtoolsSlider;
use crate::panel::devtools_slider_change::DevtoolsSliderChange;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;

/// A setting's number as a slider between its bounds, whose rail resets the setting when double-clicked.
pub(crate) struct DevtoolsNumberControl<'a> {
  pub setting: &'a DevtoolsSetting,
  pub number: &'a SettingNumber,
  pub value: f32,
  /// Rail width in points.
  pub width: f32,
}

impl DevtoolsNumberControl<'_> {
  /// Draws it into `ui`, keeping in `held` the value it is held at. Returns the setting set to the value released, or
  /// reset.
  pub(crate) fn show(self, ui: &mut egui::Ui, held: &mut DevtoolsHeldInput<f32>) -> Option<DevtoolsSettingChange> {
    let slider: DevtoolsSlider<'_> = DevtoolsSlider {
      key: &self.setting.path,
      value: self.value,
      range: self.number.min..=self.number.max,
      is_integer: self.number.is_integer,
      width: self.width,
    };

    slider.show(ui, held).map(|change| match change {
      DevtoolsSliderChange::Value(value) => self.setting.create_change(Self::create_value(self.number, value)),
      DevtoolsSliderChange::Reset => self.setting.create_reset(),
    })
  }

  /// Returns `value` as `number` takes it: whole for a whole number.
  pub(super) fn create_value(number: &SettingNumber, value: f32) -> SettingValue {
    if number.is_integer {
      SettingValue::Whole(value.round() as i64)
    } else {
      SettingValue::Fraction(value)
    }
  }
}
