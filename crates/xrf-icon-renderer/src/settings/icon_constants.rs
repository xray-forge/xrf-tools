use xrf_setting_schema::{SettingNode, SettingSchema};

use crate::settings::{IconPresetEntry, IconSettings, IconView, IconViewEntry};

/// How an icon's model may be turned, and between which bounds.
#[xrf_ipc::constant]
pub(crate) fn icon_view_schema() -> SettingNode {
  IconView::describe()
}

/// The view of a model that is no item's.
#[xrf_ipc::constant]
pub(crate) fn default_icon_view() -> IconView {
  IconView::default()
}

/// How each kind of item is turned until one is given a view of its own.
#[xrf_ipc::constant]
pub(crate) fn icon_views() -> Vec<IconViewEntry> {
  IconViewEntry::list_all()
}

/// Pixels a cell is offered to be drawn with on each side.
#[xrf_ipc::constant]
pub(crate) fn icon_densities() -> Vec<u32> {
  IconSettings::DENSITIES.to_vec()
}

/// Pixels a cell is drawn with unless asked otherwise.
#[xrf_ipc::constant]
pub(crate) fn default_icon_density() -> u32 {
  IconSettings::DEFAULT_DENSITY
}

/// The looks offered to start from, the default first.
#[xrf_ipc::constant]
pub(crate) fn icon_presets() -> Vec<IconPresetEntry> {
  IconPresetEntry::list_all()
}
