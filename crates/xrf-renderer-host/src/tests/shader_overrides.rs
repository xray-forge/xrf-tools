use std::path::PathBuf;

use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayMountMode, XrayRoots, XraySearch, XrayVfsHost};

use crate::shader_overrides::ShaderOverrides;

#[test]
fn reads_the_module_files_under_the_shaders_directory_by_module_name() {
  let root: PathBuf =
    GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "tree")).expect("the tree is made");
  let shaders: PathBuf = root.join("shaders").join("xrf");

  xrf_fs::create_dir_all(shaders.join("common")).expect("the module's directory is made");
  xrf_fs::write(shaders.join("common").join("frame.wgsl"), "// overridden").expect("the override is written");
  xrf_fs::write(shaders.join("nothing.wgsl"), "// no module").expect("a stray file is written");

  let search: XraySearch = XrayVfsHost::default()
    .search(&XrayRoots::one(root, XrayMountMode::Directory))
    .expect("the tree mounts");
  let overrides = ShaderOverrides::read(&search, ["common/frame", "common/other"]).expect("the overrides read");

  assert_eq!(overrides.len(), 1, "only files named after a module are read");
  assert_eq!(overrides.get("common/frame").map(String::as_str), Some("// overridden"));
}
