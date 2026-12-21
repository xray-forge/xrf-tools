use xrf_setting_schema::SettingValue;

use crate::panel::devtools_combo::DevtoolsCombo;
use crate::panel::devtools_combo_empty::DevtoolsComboEmpty;
use crate::panel::devtools_combo_pick::DevtoolsComboPick;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;

/// A setting's value picked from a list of `values`, each shown as the setting shows it. One that may be unset offers
/// its none word first, and shows it for a value the list does not hold.
pub(crate) struct DevtoolsChoiceControl<'a> {
  pub setting: &'a DevtoolsSetting,
  pub values: Vec<SettingValue>,
  /// Width in points.
  pub width: f32,
}

impl DevtoolsChoiceControl<'_> {
  /// Draws it into `ui`, returning the setting set to another value or unset.
  pub(crate) fn show(self, ui: &mut egui::Ui) -> Option<DevtoolsSettingChange> {
    let Self { setting, values, width } = self;
    let labels: Vec<String> = values.iter().map(|value| setting.format_value(Some(value))).collect();
    let picked: Option<usize> = values.iter().position(|value| setting.value.as_ref() == Some(value));
    let shown: String = setting.format_shown();
    let list: DevtoolsCombo<'_> = DevtoolsCombo {
      key: &setting.path,
      names: &labels,
      picked: picked.map(|index| &labels[index]),
      empty: match &setting.field.none {
        Some(none) => DevtoolsComboEmpty::Offered(none),
        None => DevtoolsComboEmpty::Shown(&shown),
      },
      width,
    };

    match list.show(ui)? {
      DevtoolsComboPick::Name(label) => {
        let index: usize = labels.iter().position(|it| *it == label)?;

        (picked != Some(index)).then(|| setting.create_change(values[index].clone()))
      }
      DevtoolsComboPick::Empty => setting.value.is_some().then(|| setting.create_unset()),
    }
  }
}
