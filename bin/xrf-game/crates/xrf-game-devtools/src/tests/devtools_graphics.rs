use xrf_setting_schema::SettingValue;

use crate::panel::graphics::devtools_graphics::DevtoolsGraphics;
use crate::panel::graphics::devtools_graphics_request::DevtoolsGraphicsRequest;

#[test]
fn keeps_what_is_asked_of_the_settings_in_order_until_taken() {
  let mut graphics: DevtoolsGraphics = DevtoolsGraphics::default();
  let setting: DevtoolsGraphicsRequest = DevtoolsGraphicsRequest::Setting {
    path: String::from("view.shadows.sway_cascades"),
    value: Some(SettingValue::Whole(2)),
  };

  graphics.ask(DevtoolsGraphicsRequest::GpuTimed { is_timed: true });
  graphics.ask(setting.clone());

  assert_eq!(
    graphics.take_asked(),
    [DevtoolsGraphicsRequest::GpuTimed { is_timed: true }, setting]
  );
  assert!(graphics.take_asked().is_empty(), "taken once");
}
