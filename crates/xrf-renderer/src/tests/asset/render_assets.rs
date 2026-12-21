use std::path::{Path, PathBuf};

use crate::asset::render_assets::RenderAssets;

/// Every file in the checkout's `assets/`, by its path there.
fn list_sources(directory: &Path, names: &mut Vec<String>) {
  for entry in xrf_fs::read_dir(directory).expect("the assets directory is readable") {
    let path: PathBuf = entry.expect("an assets entry is readable").path();

    if path.is_dir() {
      list_sources(&path, names);
    } else {
      let relative: PathBuf = path
        .strip_prefix(RenderAssets::SOURCE)
        .expect("an asset lies under the assets directory")
        .to_path_buf();

      names.push(relative.to_string_lossy().replace('\\', "/"));
    }
  }
}

#[test]
fn embeds_every_file_of_its_assets_directory_byte_for_byte() {
  let mut names: Vec<String> = Vec::new();

  list_sources(Path::new(RenderAssets::SOURCE), &mut names);

  assert!(names.iter().any(|name| name == "smaa/area.png"));

  for name in &names {
    let source: Vec<u8> = xrf_fs::read(Path::new(RenderAssets::SOURCE).join(name)).expect("the asset is readable");

    assert_eq!(RenderAssets::read(name).ok(), Some(source.as_slice()), "{name}");
  }
}

#[test]
fn names_a_path_it_holds_no_asset_for() {
  let error: String = RenderAssets::read("smaa/missing.png")
    .expect_err("no asset has the path")
    .to_string();

  assert!(error.contains("smaa/missing.png"), "{error}");
}
