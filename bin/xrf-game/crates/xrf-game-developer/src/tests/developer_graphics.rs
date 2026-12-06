use crate::panel::graphics::developer_graphics::DeveloperGraphics;
use crate::panel::graphics::developer_graphics_request::DeveloperGraphicsRequest;
use crate::panel::graphics::developer_setting::DeveloperSetting;

#[test]
fn keeps_what_is_asked_of_the_settings_in_order_until_taken() {
  let mut graphics: DeveloperGraphics = DeveloperGraphics::default();
  let setting: DeveloperSetting = DeveloperSetting {
    path: String::from("render.texture_lod"),
    value: String::from("2"),
  };

  graphics.ask(DeveloperGraphicsRequest::GpuTimed { is_timed: true });
  graphics.ask(DeveloperGraphicsRequest::Setting(setting.clone()));

  assert_eq!(
    graphics.take_asked(),
    [
      DeveloperGraphicsRequest::GpuTimed { is_timed: true },
      DeveloperGraphicsRequest::Setting(setting)
    ]
  );
  assert!(graphics.take_asked().is_empty(), "taken once");
}
