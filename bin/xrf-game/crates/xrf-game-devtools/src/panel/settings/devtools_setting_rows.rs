use xrf_setting_schema::{SettingKind, SettingNumber};

use crate::panel::devtools_combo::DevtoolsCombo;
use crate::panel::devtools_combo_empty::DevtoolsComboEmpty;
use crate::panel::devtools_combo_pick::DevtoolsComboPick;
use crate::panel::devtools_draft::DevtoolsDraft;
use crate::panel::devtools_drag::DevtoolsDrag;
use crate::panel::devtools_dragged::DevtoolsDragged;
use crate::panel::devtools_field::DevtoolsField;
use crate::panel::devtools_monospace::DevtoolsMonospace;
use crate::panel::devtools_slider::DevtoolsSlider;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;
use crate::panel::settings::devtools_setting_held::DevtoolsSettingHeld;

/// A panel's settings drawn as rows of a path and a control for what each takes, as its schema describes it: a switch,
/// a bounded slider, a list of choices or a bounded value per entry of a list, one that may be unset offering its none
/// word as well; else text applied on Enter. It holds only the setting being typed or dragged.
#[derive(Debug, Default)]
pub(crate) struct DevtoolsSettingRows {
  /// Draft of the field focused in the last build, by setting path.
  editing: Option<DevtoolsDraft>,
  /// Value of the slider or list entry held in the last build, by its key, so it shows instead of the setting's value
  /// until released.
  dragged: Option<DevtoolsDragged>,
}

impl DevtoolsSettingRows {
  /// Maximum rows height in points; the rest scrolls.
  const HEIGHT: f32 = 320.0;

  /// Extra field width in characters beyond the longest value, for typing longer ones.
  const VALUE_ROOM: usize = 4;

  /// Points a list entry is dragged across for its whole range.
  const ENTRY_DRAG: f32 = 400.0;

  /// Takes what the last build held, at the start of a panel's build. Only a row drawn in this build keeps it again, so
  /// a draft never outlives its field: shut away in a closed section or gone, a setting is drawn from the store's value.
  pub(crate) fn take_held(&mut self) -> DevtoolsSettingHeld {
    DevtoolsSettingHeld {
      editing: self.editing.take(),
      dragged: self.dragged.take(),
    }
  }

  /// Draws `settings` as rows under `id`, each keyed by its path, `held` being what the last build held. Returns the
  /// settings set or unset.
  pub(crate) fn show(
    &mut self,
    ui: &mut egui::Ui,
    id: &str,
    settings: &[DevtoolsSetting],
    held: &DevtoolsSettingHeld,
  ) -> Vec<DevtoolsSettingChange> {
    let mut changes: Vec<DevtoolsSettingChange> = Vec::new();
    // Every field as wide as the longest value, so none is cut; a list's entries are each as wide as their own.
    let longest: usize = settings
      .iter()
      .filter(|setting| !matches!(Self::get_kind(setting), Some(SettingKind::List { .. })))
      .map(|setting| Self::get_shown(setting).chars().count())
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

  /// Returns the kind of value `setting` takes, where its schema describes it.
  fn get_kind(setting: &DevtoolsSetting) -> Option<&SettingKind> {
    setting.field.as_ref().map(|field| &field.kind)
  }

  /// Returns the text `setting` shows: its value, or its none word while unset.
  fn get_shown(setting: &DevtoolsSetting) -> &str {
    setting
      .value
      .as_deref()
      .or_else(|| setting.field.as_ref().and_then(|field| field.none.as_deref()))
      .unwrap_or_default()
  }

  /// Draws `setting`'s value as what it takes: a switch for a flag, a slider for a number, a list for a choice and a
  /// value per entry for a list, one that may be unset offering its none word as well; a text field for the rest or a
  /// value its kind cannot read. `last` holds the previous build's draft and dragged value, `next` receives this
  /// build's. Returns the value set, or `Some(None)` where it is unset.
  fn show_value(
    ui: &mut egui::Ui,
    setting: &DevtoolsSetting,
    width: f32,
    last: (Option<&DevtoolsDraft>, Option<&DevtoolsDragged>),
    next: (&mut Option<DevtoolsDraft>, &mut Option<DevtoolsDragged>),
  ) -> Option<Option<String>> {
    let key: &str = &setting.path;
    let value: Option<&str> = setting.value.as_deref();
    let none: Option<&str> = setting.field.as_ref().and_then(|field| field.none.as_deref());

    match (Self::get_kind(setting), none) {
      (Some(SettingKind::Number(number)), Some(none)) if let Ok(value) = value.map(str::parse::<f32>).transpose() => {
        Self::show_optional_number(ui, key, number, (value, none), width, last.1, next.1)
      }
      (Some(SettingKind::Flag), Some(none)) => {
        let values: [String; 2] = [true.to_string(), false.to_string()];

        Self::show_optional_choice(ui, key, &values, (value, none), width)
      }
      (Some(SettingKind::Choice { values }), Some(none)) => {
        Self::show_optional_choice(ui, key, values, (value, none), width)
      }
      (Some(SettingKind::Flag), None) if let Some(Ok(mut is_on)) = value.map(str::parse::<bool>) => ui
        .checkbox(&mut is_on, Self::get_shown(setting))
        .changed()
        .then(|| Some(is_on.to_string())),
      (Some(SettingKind::Number(number)), None) if let Some(Ok(value)) = value.map(str::parse::<f32>) => {
        Self::show_number(ui, key, number, value, width, last.1, next.1).map(Some)
      }
      (Some(SettingKind::Choice { values }), None) if let Some(value) = value => {
        let list: DevtoolsCombo<'_> = DevtoolsCombo {
          key,
          names: values,
          picked: values.iter().find(|name| *name == value),
          empty: DevtoolsComboEmpty::Shown(value),
          width,
        };

        match list.show(ui) {
          Some(DevtoolsComboPick::Name(name)) if name != value => Some(Some(name)),
          _ => None,
        }
      }
      (Some(&SettingKind::List { min, max, least, most }), None)
        if let Some(Ok(entries)) = value.map(Self::parse_list) =>
      {
        Self::show_list(ui, key, &entries, (min, max), (least, most), last.1, next.1).map(Some)
      }
      _ => {
        let field: DevtoolsField<'_> = DevtoolsField {
          key,
          value: Self::get_shown(setting),
          width,
        };

        field.show(ui, last.0, next.0).map(Some)
      }
    }
  }

  /// Draws `number` at `value` as a slider `width` wide keyed by `key`, `last` holding the previous build's dragged
  /// value and `next` receiving this build's. Returns the value released, as the console line writes it.
  fn show_number(
    ui: &mut egui::Ui,
    key: &str,
    number: &SettingNumber,
    value: f32,
    width: f32,
    last: Option<&DevtoolsDragged>,
    next: &mut Option<DevtoolsDragged>,
  ) -> Option<String> {
    let slider: DevtoolsSlider<'_> = DevtoolsSlider {
      key,
      value,
      range: number.min..=number.max,
      is_integer: number.is_integer,
      width,
    };

    slider
      .show(ui, last, next)
      .map(|value| Self::format_number(number, value))
  }

  /// Draws a number that may be unset, `value` or `none` while unset, as its slider and a box named `none` beside it,
  /// ticked while unset. The slider is greyed then, at the value unticking sets: the top of its recommended range, else
  /// its most, so a limit put back starts at its loosest. Returns the value set, or `Some(None)` where it is unset.
  fn show_optional_number(
    ui: &mut egui::Ui,
    key: &str,
    number: &SettingNumber,
    (value, none): (Option<f32>, &str),
    width: f32,
    last: Option<&DevtoolsDragged>,
    next: &mut Option<DevtoolsDragged>,
  ) -> Option<Option<String>> {
    let loosest: f32 = number.recommended.map_or(number.max, |[_, top]| top);

    ui.horizontal(|ui| {
      let slid: Option<String> = ui
        .add_enabled_ui(value.is_some(), |ui| {
          Self::show_number(ui, key, number, value.unwrap_or(loosest), width, last, next)
        })
        .inner;
      let mut is_unset: bool = value.is_none();

      if ui.checkbox(&mut is_unset, none).changed() {
        return Some((!is_unset).then(|| Self::format_number(number, loosest)));
      }

      slid.map(Some)
    })
    .inner
  }

  /// Draws a choice that may be unset, `value` or `none` while unset, as a list `width` wide keyed by `key` offering
  /// `none` first. Returns the value picked, or `Some(None)` where it is unset; a value the list does not hold shows as
  /// `none` and any pick sets it.
  fn show_optional_choice(
    ui: &mut egui::Ui,
    key: &str,
    values: &[String],
    (value, none): (Option<&str>, &str),
    width: f32,
  ) -> Option<Option<String>> {
    let list: DevtoolsCombo<'_> = DevtoolsCombo {
      key,
      names: values,
      picked: value.and_then(|value| values.iter().find(|name| *name == value)),
      empty: DevtoolsComboEmpty::Offered(none),
      width,
    };

    match list.show(ui)? {
      DevtoolsComboPick::Name(name) => (value != Some(name.as_str())).then_some(Some(name)),
      DevtoolsComboPick::Empty => value.is_some().then_some(None),
    }
  }

  /// Draws a list as a value per entry, each dragged within `min` to `max` and keyed by `key` and its place, then a
  /// button adding one like the last while it holds fewer than `most`, and one taking the last away while it holds more
  /// than `least`: none for one that holds its count, as a colour's channels do. `last` holds the previous build's
  /// dragged value, `next` receives this build's. Returns the list changed, as the console line writes it.
  fn show_list(
    ui: &mut egui::Ui,
    key: &str,
    entries: &[f32],
    (min, max): (f32, f32),
    (least, most): (u32, u32),
    last: Option<&DevtoolsDragged>,
    next: &mut Option<DevtoolsDragged>,
  ) -> Option<String> {
    ui.horizontal(|ui| {
      let mut changed: Option<Vec<f32>> = None;

      for (index, entry) in entries.iter().enumerate() {
        let entry_key: String = format!("{key}.{index}");
        let drag: DevtoolsDrag<'_> = DevtoolsDrag {
          key: &entry_key,
          value: *entry,
          range: min..=max,
          speed: f64::from((max - min) / Self::ENTRY_DRAG),
        };

        if let Some(value) = drag.show(ui, last, next) {
          let mut list: Vec<f32> = entries.to_vec();

          list[index] = value;
          changed = Some(list);
        }
      }

      if entries.len() < most as usize && ui.small_button("+").clicked() {
        changed = Some([entries, &[entries.last().copied().unwrap_or(min)]].concat());
      }

      if let Some((_, kept)) = entries.split_last()
        && entries.len() > least as usize
        && ui.small_button("-").clicked()
      {
        changed = Some(kept.to_vec());
      }

      changed.map(|list| Self::format_list(&list))
    })
    .inner
  }

  /// Parses a list as the console writes it, its entries separated by commas.
  fn parse_list(text: &str) -> Result<Vec<f32>, std::num::ParseFloatError> {
    text
      .split(',')
      .map(str::trim)
      .filter(|entry| !entry.is_empty())
      .map(str::parse::<f32>)
      .collect()
  }

  /// Formats a list as the console line writes it.
  fn format_list(entries: &[f32]) -> String {
    entries.iter().map(f32::to_string).collect::<Vec<String>>().join(", ")
  }

  /// Formats `value` as the console line writes `number`: whole for a whole number.
  fn format_number(number: &SettingNumber, value: f32) -> String {
    if number.is_integer {
      format!("{value:.0}")
    } else {
      value.to_string()
    }
  }
}
