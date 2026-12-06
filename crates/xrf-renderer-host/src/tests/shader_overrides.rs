use std::fs;
use std::path::PathBuf;

use xrf_renderer::EmbeddedShaders;
use xrf_test_utils::GeneratedResources;
use xrf_vfs::{XrayMountMode, XrayRoots, XraySearch, XrayVfsHost};

use crate::shader_overrides::ShaderOverrides;

#[test]
fn reads_the_module_files_under_the_shaders_folder_by_module_name() {
  let root: PathBuf =
    GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "tree")).expect("the tree is made");
  let (name, _): (&str, &str) = EmbeddedShaders::list()[0];
  let shaders: PathBuf = root.join("shaders").join("xrf");

  fs::create_dir_all(
    EmbeddedShaders::get_file(&shaders, name)
      .parent()
      .expect("a module file has a folder"),
  )
  .expect("the module's folder is made");
  fs::write(EmbeddedShaders::get_file(&shaders, name), "// overridden").expect("the override is written");
  fs::write(shaders.join("nothing.wgsl"), "// no module").expect("a stray file is written");

  let search: XraySearch = XrayVfsHost::default()
    .search(&XrayRoots::one(root, XrayMountMode::Directory))
    .expect("the tree mounts");
  let overrides = ShaderOverrides::read(&search).expect("the overrides read");

  assert_eq!(overrides.len(), 1, "only files named after a module are read");
  assert_eq!(overrides.get(name).map(String::as_str), Some("// overridden"));
}
