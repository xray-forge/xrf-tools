use xrf_setting_schema::{SettingNode, SettingSchema};

use crate::capture::object::render_object_look::RenderObjectLook;

/// Everything a captured object's look holds, what it takes and between which bounds.
#[xrf_ipc::constant]
pub(crate) fn render_object_look_schema() -> SettingNode {
  RenderObjectLook::describe()
}

/// The look an object is captured in until another is chosen.
#[xrf_ipc::constant]
pub(crate) fn render_default_object_look() -> RenderObjectLook {
  RenderObjectLook::default()
}
