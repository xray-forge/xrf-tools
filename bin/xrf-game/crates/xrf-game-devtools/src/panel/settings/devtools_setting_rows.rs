use xrf_setting_schema::SettingKind;

use crate::panel::devtools_combo::DevtoolsCombo;
use crate::panel::devtools_combo_empty::DevtoolsComboEmpty;
use crate::panel::devtools_combo_pick::DevtoolsComboPick;
use crate::panel::devtools_draft::DevtoolsDraft;
use crate::panel::devtools_dragged::DevtoolsDragged;
use crate::panel::devtools_field::DevtoolsField;
use crate::panel::devtools_monospace::DevtoolsMonospace;
use crate::panel::devtools_slider::DevtoolsSlider;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;
use crate::panel::settings::devtools_setting_held::DevtoolsSettingHeld;

/// A panel's settings drawn as rows of a path and a control for what each takes, as its schema describes it: a switch,
/// a bounded slider or a list, else text applied on Enter. It holds only the setting being typed or dragged.
#[derive(Debug, Default)]
pub(crate) struct DevtoolsSettingRows {
  /// Draft of the field focused in the last build, by setting path.
  editing: Option<DevtoolsDraft>,
  /// Value of the slider held in the last build, by setting path, so it shows instead of the setting's value until
  /// released.
  dragged: Option<DevtoolsDragged>,
}

impl DevtoolsSettingRows {
  /// Maximum rows height in points; the rest scrolls.
  const HEIGHT: f32 = 320.0;

  /// Extra field width in characters beyond the longest value, for typing longer ones.
  const VALUE_ROOM: usize = 4;

  /// Takes what the last build held, at the start of a panel's build. Only a row drawn in this build keeps it again, so
  /// a draft never outlives its field: shut away in a closed section or gone, a setting is drawn from the store's value.
  pub(crate) fn take_held(&mut self) -> DevtoolsSettingHeld {
    DevtoolsSettingHeld {
      editing: self.editing.take(),
      dragged: self.dragged.take(),
    }
  }

  /// Draws `settings` as rows under `id`, each keyed by its path, `held` being what the last build held. Returns the
  /// settings set, as console lines write them.
  pub(crate) fn show(
    &mut self,
    ui: &mut egui::Ui,
    id: &str,
    settings: &[DevtoolsSetting],
    held: &DevtoolsSettingHeld,
  ) -> Vec<DevtoolsSettingChange> {
    let mut changes: Vec<DevtoolsSettingChange> = Vec::new();
    // Every field as wide as the longest value, so none is cut.
    let longest: usize = settings
      .iter()
      .map(|setting| setting.value.chars().count())
      .max()
      .unwrap_or(0);
    let width: f32 = DevtoolsMonospace::measure(ui, longest + Self::VALUE_ROOM);

    egui::ScrollArea::vertical()
      .id_salt(format!("{id}_settings"))
      .max_height(Self::HEIGHT)
      .show(ui, |ui| {
        egui::Grid::new(format!("{id}_setting_rows"))
          .num_columns(2)
          .spacing(egui::vec2(16.0, 2.0))
          .show(ui, |ui| {
            for setting in settings {
              ui.label(&setting.path);

              let last: (Option<&DevtoolsDraft>, Option<&DevtoolsDragged>) =
                (held.editing.as_ref(), held.dragged.as_ref());

              if let Some(value) = Self::show_value(ui, setting, width, last, (&mut self.editing, &mut self.dragged)) {
                changes.push(DevtoolsSettingChange {
                  path: setting.path.clone(),
                  value,
                });
              }

              ui.end_row();
            }
          });
      });

    changes
  }

  /// Draws `setting`'s value as what it takes: a switch for a flag, a slider for a number, a list for a choice, and a
  /// text field for the rest or a value its kind cannot read, such as an unset `none`. `last` holds the previous build's
  /// draft and slider value, `next` receives this build's. Returns the value set, as the console line writes it.
  fn show_value(
    ui: &mut egui::Ui,
    setting: &DevtoolsSetting,
    width: f32,
    last: (Option<&DevtoolsDraft>, Option<&DevtoolsDragged>),
    next: (&mut Option<DevtoolsDraft>, &mut Option<DevtoolsDragged>),
  ) -> Option<String> {
    match setting.field.as_ref().map(|field| &field.kind) {
      Some(SettingKind::Flag) if let Ok(mut is_on) = setting.value.parse::<bool>() => ui
        .checkbox(&mut is_on, setting.value.as_str())
        .changed()
        .then(|| is_on.to_string()),
      Some(SettingKind::Number(number)) if let Ok(value) = setting.value.parse::<f32>() => {
        let slider: DevtoolsSlider<'_> = DevtoolsSlider {
          key: &setting.path,
          value,
          range: number.min..=number.max,
          is_integer: number.is_integer,
          width,
        };

        slider.show(ui, last.1, next.1).map(|value| {
          if number.is_integer {
            format!("{value:.0}")
          } else {
            value.to_string()
          }
        })
      }
      Some(SettingKind::Choice { values }) => {
        let list: DevtoolsCombo<'_> = DevtoolsCombo {
          key: &setting.path,
          names: values,
          picked: values.iter().find(|value| **value == setting.value),
          empty: DevtoolsComboEmpty::Shown(&setting.value),
          width,
        };

        match list.show(ui) {
          Some(DevtoolsComboPick::Name(value)) if value != setting.value => Some(value),
          _ => None,
        }
      }
      _ => {
        let field: DevtoolsField<'_> = DevtoolsField {
          key: &setting.path,
          value: &setting.value,
          width,
        };

        field.show(ui, last.0, next.0)
      }
    }
  }
}
