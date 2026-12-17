use std::path::{Path, PathBuf};

use xrf_testing::GeneratedResources;

use crate::viewer::LevelViewerDirectory;

#[test]
fn numbers_a_screenshot_whose_name_is_taken() {
  let directory: PathBuf = GeneratedResources::path("level-viewer-free-screenshot");

  xrf_fs::create_dir_all(&directory).expect("the directory to be made");

  for name in ["zaton.png", "zaton-2.png", "zaton-3.png"] {
    let _ = xrf_fs::remove_file(directory.join(name));
  }

  assert_eq!(
    LevelViewerDirectory::find_free_screenshot(&directory, "zaton").expect("a free name"),
    directory.join("zaton.png")
  );

  xrf_fs::write(directory.join("zaton.png"), b"").expect("the first to be written");
  xrf_fs::write(directory.join("zaton-2.png"), b"").expect("the second to be written");

  assert_eq!(
    LevelViewerDirectory::find_free_screenshot(&directory, "zaton").expect("a free name"),
    directory.join("zaton-3.png")
  );
}

#[test]
fn refuses_a_screenshot_name_that_is_not_one_file_name() {
  for name in [
    "",
    "..",
    ".hidden",
    "nested/zaton",
    "..\\zaton",
    "C:zaton",
    "zaton?",
    "za|ton",
  ] {
    assert!(
      LevelViewerDirectory::find_free_screenshot(Path::new("screenshots"), name).is_err(),
      "'{name}' must not name a screenshot"
    );
  }
}

#[test]
fn takes_only_a_json_file_for_a_view() {
  assert!(LevelViewerDirectory::require_view_file(Path::new("C:/views/zaton.json")).is_ok());
  assert!(LevelViewerDirectory::require_view_file(Path::new("C:/views/zaton.JSON")).is_ok());
  assert!(LevelViewerDirectory::require_view_file(Path::new("C:/views/zaton.png")).is_err());
  assert!(LevelViewerDirectory::require_view_file(Path::new("C:/Windows/win.ini")).is_err());
  assert!(LevelViewerDirectory::require_view_file(Path::new("C:/views/zaton")).is_err());
}

#[test]
fn takes_only_a_video_directly_in_the_recordings_directory() {
  let directory: &Path = Path::new("appdata/level-viewer/recordings");

  assert!(LevelViewerDirectory::is_recording(
    directory,
    &directory.join("zaton-20261104-230005.mp4")
  ));
  assert!(LevelViewerDirectory::is_recording(
    directory,
    &directory.join("zaton.MP4")
  ));
  assert!(!LevelViewerDirectory::is_recording(
    directory,
    &directory.join("zaton.png")
  ));
  assert!(!LevelViewerDirectory::is_recording(
    directory,
    &directory.join("nested").join("zaton.mp4")
  ));
  assert!(!LevelViewerDirectory::is_recording(
    Path::new("appdata/level-viewer/screenshots"),
    &directory.join("zaton.mp4")
  ));
}

#[test]
fn takes_only_an_image_directly_in_the_screenshots_directory() {
  let directory: &Path = Path::new("appdata/level-viewer/screenshots");

  assert!(LevelViewerDirectory::is_screenshot(
    directory,
    &directory.join("zaton-20261020-070509.png")
  ));
  assert!(LevelViewerDirectory::is_screenshot(
    directory,
    &directory.join("zaton.PNG")
  ));
  assert!(!LevelViewerDirectory::is_screenshot(
    directory,
    &directory.join("zaton.json")
  ));
  assert!(!LevelViewerDirectory::is_screenshot(
    directory,
    &directory.join("nested").join("zaton.png")
  ));
  assert!(!LevelViewerDirectory::is_screenshot(
    directory,
    &directory.join("..").join("logs.png")
  ));
  assert!(!LevelViewerDirectory::is_screenshot(
    directory,
    Path::new("C:/Windows/zaton.png")
  ));
}
