use std::path::Path;

use crate::module::{DumpModule, ModuleId};

#[test]
fn reads_a_windows_guid_in_the_order_it_is_written_out() {
  let id: ModuleId = ModuleId::of_windows(
    [
      0x33, 0x22, 0x11, 0x00, 0x55, 0x44, 0x77, 0x66, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF,
    ],
    2,
  );

  assert_eq!(id.to_string(), "00112233445566778899AABBCCDDEEFF2");
}

#[test]
fn takes_the_file_name_of_a_path_from_any_system() {
  for path in ["C:\\Games\\XRF\\xrf-game.exe", "/opt/xrf/xrf-game.exe", "xrf-game.exe"] {
    assert_eq!(DumpModule::get_file_name(Path::new(path)), "xrf-game.exe");
  }
}
