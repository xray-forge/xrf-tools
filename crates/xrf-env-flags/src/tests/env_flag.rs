use crate::env_flag_reading::EnvFlagReading;
use crate::env_flags::EnvFlags;

fn read(raw: Option<&str>) -> EnvFlagReading {
  EnvFlags::RENDER_BACKEND.to_reading_of(raw.map(String::from))
}

#[test]
fn reports_a_blank_value_as_unset_rather_than_refused() {
  for raw in [None, Some(""), Some("  ")] {
    assert!(!read(raw).is_set(), "{raw:?}");
    assert!(!read(raw).is_refused(), "{raw:?}");
  }
}

#[test]
fn reports_a_value_as_set_beside_what_applies() {
  let taken: EnvFlagReading = read(Some(" Vulkan "));
  let refused: EnvFlagReading = read(Some("dx12"));

  assert_eq!(taken.value.as_deref(), Some(" Vulkan "));
  assert_eq!(taken.applied.as_deref(), Some("vulkan"));
  assert!(!taken.is_refused());
  assert!(refused.is_set() && refused.is_refused());
}
