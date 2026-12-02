use std::fs::{self, File};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use crate::bridge::game_bridge_build::GameBridgeBuild;

/// Test folder holding a running copy and the built bridge, each with a given modified time.
struct BuildFolder {
  /// Folder, removed when the test ends.
  folder: PathBuf,
}

impl BuildFolder {
  /// Creates an empty folder named for `test`.
  fn new(test: &str) -> Self {
    let folder: PathBuf = std::env::temp_dir().join(format!("xrf-game-mcp-build-{test}-{}", std::process::id()));

    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the folder");

    Self { folder }
  }

  /// Writes file `name` with modified time `modified`.
  fn write(&self, name: &str, modified: SystemTime) -> PathBuf {
    let path: PathBuf = self.folder.join(name);

    File::create(&path)
      .and_then(|file| file.set_modified(modified))
      .expect("the file");

    path
  }
}

impl Drop for BuildFolder {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.folder);
  }
}

#[test]
fn tells_a_session_running_a_copy_of_a_newer_build_beside_it() {
  let folder: BuildFolder = BuildFolder::new("newer");
  let copied: SystemTime = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
  let running: PathBuf = folder.write("xrf-game-mcp.session-1.exe", copied);
  let built: PathBuf = folder.write("xrf-game-mcp.exe", copied + Duration::from_secs(90));
  let newer: String = GameBridgeBuild::new(running, built.clone())
    .describe_newer()
    .expect("a newer build");

  assert_eq!(
    newer,
    format!(
      "A newer build of the bridge stands at '{}', written 90 s after the one this session runs; reconnect the \
       xrf-game server to run it.",
      built.display()
    )
  );
}

#[test]
fn tells_nothing_of_the_same_an_older_or_no_build() {
  let folder: BuildFolder = BuildFolder::new("same");
  let copied: SystemTime = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
  let running: PathBuf = folder.write("xrf-game-mcp.session-1.exe", copied);
  let built: PathBuf = folder.write("xrf-game-mcp.exe", copied);

  assert_eq!(
    GameBridgeBuild::new(running.clone(), built.clone()).describe_newer(),
    None
  );
  assert_eq!(
    GameBridgeBuild::new(built.clone(), built.clone()).describe_newer(),
    None
  );

  // A copy whose time was kept to the millisecond is the same build.
  folder.write("xrf-game-mcp.exe", copied + Duration::from_micros(245));

  assert_eq!(
    GameBridgeBuild::new(running.clone(), built.clone()).describe_newer(),
    None
  );

  folder.write("xrf-game-mcp.exe", copied - Duration::from_secs(60));

  assert_eq!(
    GameBridgeBuild::new(running.clone(), built.clone()).describe_newer(),
    None
  );

  fs::remove_file(&built).expect("removed");

  assert_eq!(GameBridgeBuild::new(running, built).describe_newer(), None);
}
