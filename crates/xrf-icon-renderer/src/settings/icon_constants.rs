use xrf_setting_schema::{SettingNode, SettingSchema};

use crate::settings::{IconPresetEntry, IconQuality, IconView};

/// Returns the schema of the icon view settings, with their bounds.
#[xrf_ipc::constant]
pub(crate) fn icon_view_schema() -> SettingNode {
  IconView::describe()
}

/// Returns the view of a model that belongs to no item.
#[xrf_ipc::constant]
pub(crate) fn default_icon_view() -> IconView {
  IconView::default()
}

/// Returns the densities offered, in pixels per cell side.
#[xrf_ipc::constant]
pub(crate) fn icon_densities() -> Vec<u32> {
  IconQuality::DENSITIES.to_vec()
}

/// Returns the default density, in pixels per cell side.
#[xrf_ipc::constant]
pub(crate) fn default_icon_density() -> u32 {
  IconQuality::DEFAULT_DENSITY
}

/// Returns the presets offered, the default first.
#[xrf_ipc::constant]
pub(crate) fn icon_presets() -> Vec<IconPresetEntry> {
  IconPresetEntry::list_all()
}
