use std::ops::RangeInclusive;

use xrf_setting_schema::{SettingKind, SettingNumber, SettingValue};

use crate::panel::devtools_combo::DevtoolsCombo;
use crate::panel::devtools_combo_empty::DevtoolsComboEmpty;
use crate::panel::devtools_combo_pick::DevtoolsComboPick;
use crate::panel::devtools_drag::DevtoolsDrag;
use crate::panel::devtools_dragged::DevtoolsDragged;
use crate::panel::devtools_monospace::DevtoolsMonospace;
use crate::panel::devtools_reset_button::DevtoolsResetButton;
use crate::panel::devtools_slider::DevtoolsSlider;
use crate::panel::devtools_slider_change::DevtoolsSliderChange;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;
use crate::panel::settings::devtools_setting_choice::DevtoolsSettingChoice;

/// A panel's settings drawn as rows of a path, a reset to its reference and a control for what each takes, as its
/// schema describes it: a switch, a bounded slider, a list of choices or a bounded value per entry of a list, one that
/// may be unset offering its none word as well. It holds only the value being dragged.
#[derive(Debug, Default)]
pub(crate) struct DevtoolsSettingRows {
  /// Value of the slider or list entry held in the last build, by its key, so it shows instead of the setting's value
  /// until released.
  dragged: Option<DevtoolsDragged>,
}

impl DevtoolsSettingRows {
  /// Maximum rows height in points; the rest scrolls.
  const HEIGHT: f32 = 320.0;

  /// Extra control width in characters beyond the longest value, so a value a slider shows wider still fits.
  const VALUE_ROOM: usize = 4;

  /// Points a list entry is dragged across for its whole range.
  const ENTRY_DRAG: f32 = 400.0;

  /// Takes the value the last build dragged, at the start of a panel's build. Only a row drawn in this build keeps it
  /// again, so a drag never outlives its control: shut away in a closed section or gone, a setting is drawn from the
  /// store's value.
  pub(crate) fn take_dragged(&mut self) -> Option<DevtoolsDragged> {
    self.dragged.take()
  }

  /// Draws `settings` as rows under `id`, each keyed by its path, `dragged` being the value the last build dragged.
  /// Returns the settings set or unset.
  pub(crate) fn show(
    &mut self,
    ui: &mut egui::Ui,
    id: &str,
    settings: &[DevtoolsSetting],
    dragged: Option<&DevtoolsDragged>,
  ) -> Vec<DevtoolsSettingChange> {
    let mut changes: Vec<DevtoolsSettingChange> = Vec::new();
    // Every control as wide as the longest value, so none is cut; a list's entries are each as wide as their own.
    let longest: usize = settings
      .iter()
      .filter(|setting| !matches!(setting.field.kind, SettingKind::List { .. }))
      .map(|setting| Self::format_shown(setting).chars().count())
      .max()
      .unwrap_or(0);
    let width: f32 = DevtoolsMonospace::measure(ui, longest + Self::VALUE_ROOM);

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

              let reset: Option<Option<SettingValue>> =
                Self::show_reset(ui, setting).then(|| setting.reference.value.clone());
              let set: Option<Option<SettingValue>> = Self::show_value(ui, setting, width, dragged, &mut self.dragged);

              // A click on the reset also ends typing in the control beside it, whose value it replaces.
              if let Some(value) = reset.or(set) {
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

  /// Draws `setting`'s reset while it is changed, its room kept otherwise, so no row moves as it comes and goes.
  /// Returns whether it was clicked.
  fn show_reset(ui: &mut egui::Ui, setting: &DevtoolsSetting) -> bool {
    let reference: String = Self::format_value(setting, setting.reference.value.as_ref());
    let button: DevtoolsResetButton<'_> = DevtoolsResetButton {
      label: &format!("Reset to {}: {reference}", setting.reference.label),
    };

    ui.add_visible(setting.is_changed(), button).clicked()
  }

  /// Returns the text `setting` shows.
  fn format_shown(setting: &DevtoolsSetting) -> String {
    Self::format_value(setting, setting.value.as_ref())
  }

  /// Returns `value` as `setting` shows it: a choice by its label, or its none word for `None`.
  fn format_value(setting: &DevtoolsSetting, value: Option<&SettingValue>) -> String {
    match value {
      None => setting.field.none.clone().unwrap_or_default(),
      Some(SettingValue::Flag(is_on)) => is_on.to_string(),
      Some(SettingValue::Whole(value)) => value.to_string(),
      Some(SettingValue::Fraction(value)) => value.to_string(),
      Some(SettingValue::Choice(word)) => setting
        .choices
        .iter()
        .find(|choice| choice.word == *word)
        .map_or_else(|| word.clone(), |choice| choice.label.clone()),
      Some(SettingValue::List(entries)) => entries.iter().map(f32::to_string).collect::<Vec<String>>().join(", "),
    }
  }

  /// Draws `setting`'s value as what it takes: a switch for a flag, a slider for a number, a list for a choice and a
  /// value per entry for a list, one that may be unset offering its none word as well. A value of another kind than its
  /// schema's, which typed access never gives, and a supplied choice its host lists no words for show as text. `last`
  /// holds the previous build's dragged value, `next` receives this build's. Returns the value set, or `Some(None)`
  /// where it is unset.
  fn show_value(
    ui: &mut egui::Ui,
    setting: &DevtoolsSetting,
    width: f32,
    last: Option<&DevtoolsDragged>,
    next: &mut Option<DevtoolsDragged>,
  ) -> Option<Option<SettingValue>> {
    let key: &str = &setting.path;
    let none: Option<&str> = setting.field.none.as_deref();

    match (&setting.field.kind, &setting.value) {
      (SettingKind::Flag, Some(SettingValue::Flag(is_on))) if none.is_none() => {
        let label: String = is_on.to_string();
        let mut is_on: bool = *is_on;

        ui.checkbox(&mut is_on, label)
          .changed()
          .then_some(Some(SettingValue::Flag(is_on)))
      }
      (SettingKind::Flag, Some(SettingValue::Flag(_)) | None) if let Some(none) = none => {
        let choices: [DevtoolsSettingChoice; 2] = [true, false].map(|is_on| DevtoolsSettingChoice {
          word: is_on.to_string(),
          label: is_on.to_string(),
        });
        let word: Option<String> = match setting.value {
          Some(SettingValue::Flag(is_on)) => Some(is_on.to_string()),
          _ => None,
        };
        let picked: Option<Option<String>> = Self::show_choice(ui, key, &choices, word.as_deref(), Some(none), width);

        picked.map(|word| word.map(|word| SettingValue::Flag(word == true.to_string())))
      }
      (SettingKind::Number(number), Some(SettingValue::Whole(_) | SettingValue::Fraction(_)) | None) => {
        match (Self::get_number(setting.value.as_ref()), none) {
          (value, Some(none)) => Self::show_optional_number(ui, setting, number, (value, none), width, last, next),
          (Some(value), None) => Self::show_number(ui, setting, number, value, width, last, next),
          (None, None) => Self::show_text(ui, setting),
        }
      }
      (SettingKind::Choice { .. } | SettingKind::Supplied { .. }, Some(SettingValue::Choice(_)) | None)
        if !setting.choices.is_empty() =>
      {
        let word: Option<&str> = match &setting.value {
          Some(SettingValue::Choice(word)) => Some(word),
          _ => None,
        };

        if word.is_none() && none.is_none() {
          return Self::show_text(ui, setting);
        }

        Self::show_choice(ui, key, &setting.choices, word, none, width).map(|word| word.map(SettingValue::Choice))
      }
      (&SettingKind::List { min, max, least, most }, Some(SettingValue::List(entries))) if none.is_none() => {
        Self::show_list(ui, key, entries, min..=max, least..=most, last, next)
          .map(|list| Some(SettingValue::List(list)))
      }
      _ => Self::show_text(ui, setting),
    }
  }

  /// Draws `setting`'s value as text, which sets nothing.
  fn show_text(ui: &mut egui::Ui, setting: &DevtoolsSetting) -> Option<Option<SettingValue>> {
    ui.label(Self::format_shown(setting));

    None
  }

  /// Draws `setting`'s `number` at `value` as a slider `width` wide, `last` holding the previous build's dragged value
  /// and `next` receiving this build's. Returns the value released, whole for a whole number, or
  /// the one it resets to, which may be unset.
  fn show_number(
    ui: &mut egui::Ui,
    setting: &DevtoolsSetting,
    number: &SettingNumber,
    value: f32,
    width: f32,
    last: Option<&DevtoolsDragged>,
    next: &mut Option<DevtoolsDragged>,
  ) -> Option<Option<SettingValue>> {
    let slider: DevtoolsSlider<'_> = DevtoolsSlider {
      key: &setting.path,
      value,
      range: number.min..=number.max,
      is_integer: number.is_integer,
      width,
    };

    slider.show(ui, last, next).map(|change| match change {
      DevtoolsSliderChange::Value(value) => Some(Self::create_number(number, value)),
      DevtoolsSliderChange::Reset => setting.reference.value.clone(),
    })
  }

  /// Draws `setting`'s number that may be unset, `value` or `none` while unset, as its slider and a box named `none`
  /// beside it, ticked while unset. The slider is greyed then, at the value unticking sets: the top of its recommended
  /// range, else its most, so a limit put back starts at its loosest. Returns the value set, or `Some(None)` where it
  /// is unset.
  fn show_optional_number(
    ui: &mut egui::Ui,
    setting: &DevtoolsSetting,
    number: &SettingNumber,
    (value, none): (Option<f32>, &str),
    width: f32,
    last: Option<&DevtoolsDragged>,
    next: &mut Option<DevtoolsDragged>,
  ) -> Option<Option<SettingValue>> {
    let loosest: f32 = number.recommended.map_or(number.max, |[_, top]| top);

    ui.horizontal(|ui| {
      let slid: Option<Option<SettingValue>> = ui
        .add_enabled_ui(value.is_some(), |ui| {
          Self::show_number(ui, setting, number, value.unwrap_or(loosest), width, last, next)
        })
        .inner;
      let mut is_unset: bool = value.is_none();

      if ui.checkbox(&mut is_unset, none).changed() {
        return Some((!is_unset).then(|| Self::create_number(number, loosest)));
      }

      slid
    })
    .inner
  }

  /// Draws a choice of `choices`, picked as `word`, as a list `width` wide keyed by `key` showing each by its label;
  /// one that may be unset offers its `none` word first, a word the list does not hold showing as `none` and any pick
  /// setting it. Returns the word picked, or `Some(None)` where it is unset.
  fn show_choice(
    ui: &mut egui::Ui,
    key: &str,
    choices: &[DevtoolsSettingChoice],
    word: Option<&str>,
    none: Option<&str>,
    width: f32,
  ) -> Option<Option<String>> {
    let labels: Vec<String> = choices.iter().map(|choice| choice.label.clone()).collect();
    let picked: Option<usize> = word.and_then(|word| choices.iter().position(|choice| choice.word == word));
    let list: DevtoolsCombo<'_> = DevtoolsCombo {
      key,
      names: &labels,
      picked: picked.map(|index| &labels[index]),
      empty: match none {
        Some(none) => DevtoolsComboEmpty::Offered(none),
        None => DevtoolsComboEmpty::Shown(word.unwrap_or_default()),
      },
      width,
    };

    match list.show(ui)? {
      DevtoolsComboPick::Name(label) => {
        let index: usize = labels.iter().position(|it| *it == label)?;

        (picked != Some(index)).then(|| Some(choices[index].word.clone()))
      }
      DevtoolsComboPick::Empty => word.is_some().then_some(None),
    }
  }

  /// Draws a list as a value per entry, each dragged within `range` and keyed by `key` and its place, then a button
  /// adding one like the last while it holds fewer than the most of `counts`, and one taking the last away while it
  /// holds more than the least: none for one that holds its count, as a colour's channels do. `last` holds the previous build's
  /// dragged value, `next` receives this build's. Returns the list changed.
  fn show_list(
    ui: &mut egui::Ui,
    key: &str,
    entries: &[f32],
    range: RangeInclusive<f32>,
    counts: RangeInclusive<u32>,
    last: Option<&DevtoolsDragged>,
    next: &mut Option<DevtoolsDragged>,
  ) -> Option<Vec<f32>> {
    ui.horizontal(|ui| {
      let mut changed: Option<Vec<f32>> = None;

      for (index, entry) in entries.iter().enumerate() {
        let entry_key: String = format!("{key}.{index}");
        let drag: DevtoolsDrag<'_> = DevtoolsDrag {
          key: &entry_key,
          value: *entry,
          range: range.clone(),
          speed: f64::from((range.end() - range.start()) / Self::ENTRY_DRAG),
        };

        if let Some(value) = drag.show(ui, last, next) {
          let mut list: Vec<f32> = entries.to_vec();

          list[index] = value;
          changed = Some(list);
        }
      }

      if entries.len() < *counts.end() as usize && ui.small_button("+").clicked() {
        changed = Some([entries, &[entries.last().copied().unwrap_or(*range.start())]].concat());
      }

      if let Some((_, kept)) = entries.split_last()
        && entries.len() > *counts.start() as usize
        && ui.small_button("-").clicked()
      {
        changed = Some(kept.to_vec());
      }

      changed
    })
    .inner
  }

  /// Returns the number `value` holds; `None` for one unset or of another kind.
  fn get_number(value: Option<&SettingValue>) -> Option<f32> {
    match value {
      Some(SettingValue::Whole(value)) => Some(*value as f32),
      Some(SettingValue::Fraction(value)) => Some(*value),
      _ => None,
    }
  }

  /// Returns `value` as `number` takes it: whole for a whole number.
  fn create_number(number: &SettingNumber, value: f32) -> SettingValue {
    if number.is_integer {
      SettingValue::Whole(value.round() as i64)
    } else {
      SettingValue::Fraction(value)
    }
  }
}
