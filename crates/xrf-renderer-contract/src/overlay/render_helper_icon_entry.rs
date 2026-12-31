use serde::Serialize;

use crate::overlay::render_helper_icon::RenderHelperIcon;

/// Helper icon and the `@mui/icons-material` module name of the Material icon it is made from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderHelperIconEntry {
  pub icon: RenderHelperIcon,
  pub material: &'static str,
}

impl RenderHelperIconEntry {
  pub(super) const fn new(icon: RenderHelperIcon, material: &'static str) -> Self {
    Self { icon, material }
  }
}
