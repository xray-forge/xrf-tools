use serde_json::json;

use crate::overlay::render_helper_icon::{RENDER_HELPER_ICONS, RenderHelperIcon};

#[test]
fn names_each_icon_as_it_serialises() {
  for icon in RENDER_HELPER_ICONS.iter().map(|entry| entry.icon) {
    assert_eq!(serde_json::to_value(icon).ok(), Some(json!(icon.get_name())));
    assert_eq!(RENDER_HELPER_ICONS[icon.get_index() as usize].icon, icon);
  }

  assert_eq!(RenderHelperIcon::ActorStart.get_picture_file(), "actor-start.svg");
  assert_eq!(RenderHelperIcon::Light.get_picture_file(), "light.svg");
}
