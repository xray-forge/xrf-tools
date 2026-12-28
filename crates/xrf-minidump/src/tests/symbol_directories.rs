use std::path::Path;

use crate::symbols::SymbolDirectories;

#[test]
fn never_takes_a_network_path_for_a_local_one() {
  for path in [
    "\\\\host\\share\\game.exe",
    "//host/share/game.exe",
    "\\/host\\game.exe",
    "\\\\?\\UNC\\host\\game.exe",
    "\\??\\UNC\\host\\share\\game.exe",
    "/??/UNC/host/share/game.exe",
    "C:game.exe",
    "\\Games\\game.exe",
  ] {
    assert!(!SymbolDirectories::is_local_path(Path::new(path)), "{path}");
  }

  for path in ["C:\\Games\\game.exe", "/opt/game", "game.exe", "/", ""] {
    assert!(SymbolDirectories::is_local_path(Path::new(path)), "{path}");
  }
}
