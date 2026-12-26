use xrf_setting_schema::{SettingNode, SettingSchema};

use crate::capture::object::render_object_look::RenderObjectLook;

/// Returns the schema of an object picture's look, with the bounds of each setting.
#[xrf_ipc::constant]
pub(crate) fn render_object_look_schema() -> SettingNode {
  RenderObjectLook::describe()
}

/// Returns the default look of an object picture.
#[xrf_ipc::constant]
pub(crate) fn render_default_object_look() -> RenderObjectLook {
  RenderObjectLook::default()
}
