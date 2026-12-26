use xrf_setting_schema::SettingValue;

use crate::panel::devtools_drag::DevtoolsDrag;
use crate::panel::devtools_held_input::DevtoolsHeldInput;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;

/// Control of a list setting: a drag value per entry, a button that adds an entry like the last, and one that removes
/// the last. A button shows only while the list may grow or shrink, so a fixed list, such as a colour, has neither.
pub(crate) struct DevtoolsListControl<'a> {
  pub setting: &'a DevtoolsSetting,
  pub entries: &'a [f32],
  /// Least value of an entry.
  pub min: f32,
  /// Greatest value of an entry.
  pub max: f32,
  /// Fewest entries of the list.
  pub least: u32,
  /// Most entries of the list.
  pub most: u32,
}

impl DevtoolsListControl<'_> {
  /// Points of dragging that cover an entry's whole range.
  const ENTRY_DRAG: f32 = 400.0;

  /// Draws the list into `ui` and returns the changed list. An entry in use keeps its value in `held`, by the setting's
  /// path and the entry's index.
  pub(crate) fn show(self, ui: &mut egui::Ui, held: &mut DevtoolsHeldInput<f32>) -> Option<DevtoolsSettingChange> {
    let Self {
      setting,
      entries,
      min,
      max,
      least,
      most,
    } = self;
    let mut changed: Option<Vec<f32>> = None;

    ui.horizontal(|ui| {
      for (index, entry) in entries.iter().enumerate() {
        let drag: DevtoolsDrag<'_> = DevtoolsDrag {
          key: &format!("{}.{index}", setting.path),
          value: *entry,
          range: min..=max,
          speed: f64::from((max - min) / Self::ENTRY_DRAG),
        };

        if let Some(value) = drag.show(ui, held) {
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
    });

    changed.map(|list| setting.create_change(SettingValue::List(list)))
  }
}
