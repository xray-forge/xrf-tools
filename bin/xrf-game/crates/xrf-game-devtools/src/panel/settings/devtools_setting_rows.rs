use xrf_setting_schema::{SettingKind, SettingValue};

use crate::panel::devtools_held_input::DevtoolsHeldInput;
use crate::panel::devtools_monospace::DevtoolsMonospace;
use crate::panel::devtools_reset_button::DevtoolsResetButton;
use crate::panel::settings::control::devtools_choice_control::DevtoolsChoiceControl;
use crate::panel::settings::control::devtools_flag_control::DevtoolsFlagControl;
use crate::panel::settings::control::devtools_list_control::DevtoolsListControl;
use crate::panel::settings::control::devtools_number_control::DevtoolsNumberControl;
use crate::panel::settings::control::devtools_optional_number_control::DevtoolsOptionalNumberControl;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;

/// A panel's settings drawn as rows of a path, a reset to its reference and the control for what each takes, as its
/// schema describes it. It holds only the value being dragged.
#[derive(Debug, Default)]
pub(crate) struct DevtoolsSettingRows {
  /// Value of the slider or list entry while dragged or typed, shown instead of the setting's.
  held: DevtoolsHeldInput<f32>,
}

impl DevtoolsSettingRows {
  /// Maximum rows height in points; the rest scrolls.
  const HEIGHT: f32 = 320.0;

  /// Extra control width in characters beyond the longest value, so a value a slider shows wider still fits.
  const VALUE_ROOM: usize = 4;

  /// Begins a panel's build, whether or not it draws the rows, so a drag never outlives its control.
  pub(crate) fn begin_build(&mut self) {
    self.held.begin_build();
  }

  /// Draws `settings` as rows under `id`, each keyed by its path. Returns the settings set or unset.
  pub(crate) fn show(
    &mut self,
    ui: &mut egui::Ui,
    id: &str,
    settings: &[DevtoolsSetting],
  ) -> Vec<DevtoolsSettingChange> {
    let mut changes: Vec<DevtoolsSettingChange> = Vec::new();
    let width: f32 = Self::measure_width(ui, settings);

    egui::ScrollArea::vertical()
      .id_salt(format!("{id}_settings"))
      .max_height(Self::HEIGHT)
      .show(ui, |ui| {
        egui::Grid::new(format!("{id}_setting_rows"))
          .num_columns(3)
          .spacing(egui::vec2(16.0, 2.0))
          .show(ui, |ui| {
            for setting in settings {
              ui.label(&setting.path);

              let reset: Option<DevtoolsSettingChange> = Self::show_reset(ui, setting);
              let set: Option<DevtoolsSettingChange> = self.show_control(ui, setting, width);

              // A click on the reset also ends typing in the control beside it, whose value it replaces.
              changes.extend(reset.or(set));
              ui.end_row();
            }
          });
      });

    changes
  }

  /// Measures the width every control takes: the longest value's, so none is cut; a list's entries are each as wide as
  /// their own.
  fn measure_width(ui: &egui::Ui, settings: &[DevtoolsSetting]) -> f32 {
    let longest: usize = settings
      .iter()
      .filter(|setting| !matches!(setting.field.kind, SettingKind::List { .. }))
      .map(|setting| setting.format_shown().chars().count())
      .max()
      .unwrap_or(0);

    DevtoolsMonospace::measure(ui, longest + Self::VALUE_ROOM)
  }

  /// Draws `setting`'s reset while it is changed, its room kept otherwise, so no row moves as it comes and goes.
  /// Returns the setting reset once it is clicked.
  fn show_reset(ui: &mut egui::Ui, setting: &DevtoolsSetting) -> Option<DevtoolsSettingChange> {
    let reference: String = setting.format_value(setting.reference.value.as_ref());
    let button: DevtoolsResetButton<'_> = DevtoolsResetButton {
      label: &format!("Reset to {}: {reference}", setting.reference.label),
    };

    ui.add_visible(setting.is_changed(), button)
      .clicked()
      .then(|| setting.create_reset())
  }

  /// Draws the control for what `setting` takes, `width` wide: a flag that may be unset as a list of its three states,
  /// which a switch cannot show. A value of another kind than its schema's, which typed access never gives, and a
  /// supplied choice its host lists no words for show as text, which sets nothing. Returns the setting set or unset.
  fn show_control(
    &mut self,
    ui: &mut egui::Ui,
    setting: &DevtoolsSetting,
    width: f32,
  ) -> Option<DevtoolsSettingChange> {
    let none: Option<&str> = setting.field.none.as_deref();

    match (&setting.field.kind, &setting.value) {
      (SettingKind::Flag, &Some(SettingValue::Flag(is_on))) if none.is_none() => {
        DevtoolsFlagControl { setting, is_on }.show(ui)
      }
      (SettingKind::Flag, Some(SettingValue::Flag(_)) | None) if none.is_some() => DevtoolsChoiceControl {
        setting,
        values: vec![SettingValue::Flag(true), SettingValue::Flag(false)],
        width,
      }
      .show(ui),
      (SettingKind::Number(number), Some(SettingValue::Whole(_) | SettingValue::Fraction(_)) | None)
        if let Some(none) = none =>
      {
        DevtoolsOptionalNumberControl {
          setting,
          number,
          value: setting.get_number(),
          none,
          width,
        }
        .show(ui, &mut self.held)
      }
      (SettingKind::Number(number), _) if let Some(value) = setting.get_number() => DevtoolsNumberControl {
        setting,
        number,
        value,
        width,
      }
      .show(ui, &mut self.held),
      (SettingKind::Choice { .. } | SettingKind::Supplied { .. }, Some(SettingValue::Choice(_)) | None)
        if !setting.choices.is_empty() && (setting.value.is_some() || none.is_some()) =>
      {
        DevtoolsChoiceControl {
          setting,
          values: setting
            .choices
            .iter()
            .map(|choice| SettingValue::Choice(choice.word.clone()))
            .collect(),
          width,
        }
        .show(ui)
      }
      (&SettingKind::List { min, max, least, most }, Some(SettingValue::List(entries))) if none.is_none() => {
        DevtoolsListControl {
          setting,
          entries,
          min,
          max,
          least,
          most,
        }
        .show(ui, &mut self.held)
      }
      _ => {
        ui.label(setting.format_shown());

        None
      }
    }
  }
}
