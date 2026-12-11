use std::fs;
use std::path::PathBuf;

use xrf_testing::GeneratedResources;

use crate::install_layout::InstallLayout;

fn create_install(name: &str) -> InstallLayout {
  let root: PathBuf =
    GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), name)).expect("the install is made");

  fs::create_dir_all(root.join(InstallLayout::BINARIES_DIRECTORY)).expect("the libraries directory is made");

  InstallLayout::new(root)
}

#[test]
fn finds_a_library_in_its_flat_libraries_directory() {
  let layout: InstallLayout = create_install("installed_library");
  let library: PathBuf = layout.get_root().join("bin").join("SDL3.dll");

  fs::write(&library, []).expect("the library is written");

  assert_eq!(layout.locate_library("SDL3.dll"), Some(library));
  assert_eq!(layout.locate_library("phonon.dll"), None);
}
