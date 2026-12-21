use xrf_setting_schema::SettingValue;

use crate::panel::devtools_drag::DevtoolsDrag;
use crate::panel::devtools_held_input::DevtoolsHeldInput;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;

/// A setting's list as a value dragged per entry, then a button adding one like the last and one taking the last away,
/// each drawn while the list may grow or shrink: neither for one that holds its count, as a colour's channels do.
pub(crate) struct DevtoolsListControl<'a> {
  pub setting: &'a DevtoolsSetting,
  pub entries: &'a [f32],
  /// The least each entry may be.
  pub min: f32,
  /// The most each entry may be.
  pub max: f32,
  /// The fewest entries the list holds.
  pub least: u32,
  /// The most entries the list holds.
  pub most: u32,
}

impl DevtoolsListControl<'_> {
  /// Points an entry is dragged across for its whole range.
  const ENTRY_DRAG: f32 = 400.0;

  /// Draws it into `ui`, keeping in `held` the value an entry is held at, by the setting's path and the entry's place.
  /// Returns the setting set to the list changed.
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
