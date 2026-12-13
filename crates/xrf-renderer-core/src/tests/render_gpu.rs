use xrf_setting_schema::{SettingRefusal, SettingScalar, SettingValue};

use crate::device::RenderGpu;

fn word(word: &str) -> Option<SettingValue> {
  Some(SettingValue::Choice(String::from(word)))
}

#[test]
fn writes_a_gpu_as_its_vendor_and_device_in_hexadecimal_and_reads_it_back() {
  let gpu: RenderGpu = RenderGpu {
    vendor: 0x10de,
    device: 0x2684,
  };

  assert_eq!(gpu.to_setting_value(), word("10de:2684"));
  assert_eq!(RenderGpu::from_setting_value(word("10de:2684")), Ok(gpu));
  assert_eq!(RenderGpu::from_setting_value(word("10DE:2684")), Ok(gpu), "either case");
  assert_eq!(
    RenderGpu { vendor: 0, device: 7 }.to_setting_value(),
    word("0000:0007"),
    "four digits at the least, as PCI writes them"
  );
}

#[test]
fn refuses_a_word_that_names_no_vendor_and_device() {
  for refused in ["10de", "10de:", "nvidia:2684", "10de:2684:1"] {
    assert_eq!(
      RenderGpu::from_setting_value(word(refused)),
      Err(SettingRefusal::Choice {
        value: String::from(refused),
      }),
      "{refused}"
    );
  }

  assert_eq!(
    RenderGpu::from_setting_value(Some(SettingValue::Whole(1))),
    Err(SettingRefusal::Kind { expected: "a choice" })
  );
}
