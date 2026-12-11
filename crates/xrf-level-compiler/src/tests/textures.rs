use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_fs::DirectorySource;
use xrf_testing::GeneratedResources;

use crate::input::compiler_textures::CompilerTextures;

#[test]
fn names_a_texture_by_what_precedes_its_first_dot_lowered() -> XrfResult {
  assert_eq!(CompilerTextures::get_name("Trees\\Leaf.Final.dds"), "trees\\leaf");
  assert_eq!(CompilerTextures::get_name("level_lods"), CompilerTextures::UNLOADED);
  assert_eq!(
    CompilerTextures::get_path("trees\\leaf", "thm")?.as_path(),
    Path::new("trees").join("leaf.thm")
  );

  Ok(())
}

// A drive would discard the root on Windows, and an empty name would name the root itself.
#[test]
fn refuses_a_name_that_names_no_file_below_the_root() {
  for name in [
    CompilerTextures::get_name("c:\\windows\\x.dds"),
    CompilerTextures::get_name("c:x"),
    CompilerTextures::get_name(".dds"),
  ] {
    assert!(CompilerTextures::get_path(&name, "thm").is_err(), "'{name}' is refused");
    assert!(
      CompilerTextures::read(&DirectorySource::new(vec![PathBuf::from("textures")]), &name, "thm").is_err(),
      "'{name}' is refused"
    );
  }
}

#[test]
fn reads_each_file_from_the_first_root_holding_it() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "roots"))?;
  let roots: Vec<PathBuf> = vec![root.join("first"), root.join("second")];

  for (index, extension) in [(0, "thm"), (1, "thm"), (1, "dds")] {
    std::fs::create_dir_all(roots[index].join("trees"))?;
    std::fs::write(
      roots[index].join("trees").join(format!("leaf.{extension}")),
      format!("{index}"),
    )?;
  }

  let textures: DirectorySource = DirectorySource::new(roots);

  assert_eq!(
    CompilerTextures::read(&textures, "trees\\leaf", "thm")?,
    Some(b"0".to_vec())
  );
  assert_eq!(
    CompilerTextures::read(&textures, "trees\\leaf", "dds")?,
    Some(b"1".to_vec())
  );
  assert_eq!(CompilerTextures::read(&textures, "trees\\bark", "dds")?, None);

  Ok(())
}
