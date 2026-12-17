use std::path::{Path, PathBuf};

use crate::event::platform_scancode::PlatformScancode;

fn code(name: &str) -> Option<u16> {
  PlatformScancode::from_name(name).map(|scancode| scancode.0)
}

/// Collects every Rust file under `directory` outside `tests` directories into `files`.
fn gather_sources(directory: &Path, files: &mut Vec<PathBuf>) {
  for entry in xrf_fs::read_dir(directory)
    .expect("a source directory")
    .filter_map(Result::ok)
  {
    let path: PathBuf = entry.path();

    if path.is_dir() {
      if path.file_name().is_some_and(|name| name != "tests") {
        gather_sources(&path, files);
      }
    } else if path.extension().is_some_and(|extension| extension == "rs") {
      files.push(path);
    }
  }
}

#[test]
fn names_each_key_the_game_reads_as_sdl_names_it() {
  for (name, key) in [
    ("Escape", PlatformScancode::ESCAPE),
    ("F10", PlatformScancode::F10),
    ("F12", PlatformScancode::F12),
    ("Pause", PlatformScancode::PAUSE),
    ("Left Ctrl", PlatformScancode::LEFT_CONTROL),
    ("Right Ctrl", PlatformScancode::RIGHT_CONTROL),
    ("Left Shift", PlatformScancode::LEFT_SHIFT),
    ("Right Shift", PlatformScancode::RIGHT_SHIFT),
    ("Left Alt", PlatformScancode::LEFT_ALT),
    ("Right Alt", PlatformScancode::RIGHT_ALT),
    ("W", PlatformScancode::W),
    ("A", PlatformScancode::A),
    ("S", PlatformScancode::S),
    ("D", PlatformScancode::D),
    ("X", PlatformScancode::X),
    ("N", PlatformScancode::N),
    ("Space", PlatformScancode::SPACE),
  ] {
    assert_eq!(PlatformScancode::from_name(name), Some(key), "{name}");
  }
}

#[test]
fn leaves_no_key_of_the_games_crates_written_by_its_number_outside_its_own_names() {
  let crates: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
  let own: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/event/platform_scancode.rs");
  let mut files: Vec<PathBuf> = Vec::new();

  gather_sources(&crates.join("../src"), &mut files);

  for entry in xrf_fs::read_dir(&crates)
    .expect("the game's crates")
    .filter_map(Result::ok)
  {
    let source: PathBuf = entry.path().join("src");

    if source.is_dir() {
      gather_sources(&source, &mut files);
    }
  }

  let written: Vec<String> = files
    .iter()
    .filter(|file| xrf_fs::canonicalize(file).ok() != xrf_fs::canonicalize(&own).ok())
    .flat_map(|file| {
      let text: String = xrf_fs::read_to_string(file).expect("a source file");

      text
        .match_indices("PlatformScancode(")
        .filter(|(at, found)| text[at + found.len()..].starts_with(|next: char| next.is_ascii_digit()))
        .map(|(at, _)| format!("{}:{at}", file.display()))
        .collect::<Vec<String>>()
    })
    .collect();

  assert!(files.len() > 100, "the game's sources found: {}", files.len());
  assert!(
    written.is_empty(),
    "a key written by its number, not named on PlatformScancode: {written:?}"
  );
}

#[test]
fn names_the_console_key_grave_in_any_case() {
  assert_eq!(PlatformScancode::from_name("Grave"), Some(PlatformScancode::GRAVE));
  assert_eq!(PlatformScancode::from_name(" grave "), Some(PlatformScancode::GRAVE));
  assert_eq!(PlatformScancode::from_name("`"), Some(PlatformScancode::GRAVE));
}

#[test]
fn reads_sdls_names_of_the_standard_keyboard_as_sdl_numbers_them() {
  assert_eq!(code("A"), Some(4));
  assert_eq!(code("w"), Some(26));
  assert_eq!(code("1"), Some(30));
  assert_eq!(code("0"), Some(39));
  assert_eq!(code("F12"), Some(69));
  assert_eq!(code("Keypad 0"), Some(98));
  assert_eq!(code("Keypad 7"), Some(95));
  assert_eq!(code("Space"), Some(44));
  assert_eq!(code("Left Shift"), Some(225));
  assert_eq!(code("Right GUI"), Some(231));
  assert_eq!(code("F13"), None);
  assert_eq!(code("mouse1"), None);
}
