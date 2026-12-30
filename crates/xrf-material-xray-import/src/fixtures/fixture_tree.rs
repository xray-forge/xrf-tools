use std::path::{Path, PathBuf};

use xray_shaders::fixtures::{ShaderBlenderFixture, ShaderLibraryFixture};
use xrf_testing::GeneratedResources;

use crate::fixtures::thm_fixture::ThmFixture;
use crate::surface::{XraySurfaceResolver, XraySurfaceScript};

/// Gamedata tree in the generated test resources, with real descriptors and placeholder textures.
pub struct FixtureTree {
  root: PathBuf,
}

impl FixtureTree {
  /// Creates an empty tree for `case`, removing what an earlier run left.
  ///
  /// # Panics
  ///
  /// Panics when the test resources directory cannot be created.
  pub fn new(case: &str) -> Self {
    let root: PathBuf = GeneratedResources::create_dir(&format!("xrf_material_xray_import/{case}"))
      .expect("fixture tree root is creatable");

    Self { root }
  }

  pub fn root(&self) -> &Path {
    &self.root
  }

  /// Adds a placeholder `.dds` at `textures\<reference>.dds`.
  pub fn with_texture(self, reference: &str) -> Self {
    self.write(
      &format!("textures/{}.dds", reference.replace('\\', "/")),
      reference.as_bytes(),
    );

    self
  }

  /// Adds a placeholder `.dds` to a level, at `levels\<level>\<reference>.dds`.
  pub fn with_level_texture(self, level: &str, reference: &str) -> Self {
    self.write(
      &format!("levels/{level}/{}.dds", reference.replace('\\', "/")),
      reference.as_bytes(),
    );

    self
  }

  /// Adds a descriptor at `textures\<reference>.thm`.
  pub fn with_descriptor(self, reference: &str, fixture: &ThmFixture) -> Self {
    self.write(
      &format!("textures/{}.thm", reference.replace('\\', "/")),
      &fixture.to_bytes(),
    );

    self
  }

  /// Adds a descriptor to a level, at `levels\<level>\<reference>.thm`.
  pub fn with_level_descriptor(self, level: &str, reference: &str, fixture: &ThmFixture) -> Self {
    self.write(
      &format!("levels/{level}/{}.thm", reference.replace('\\', "/")),
      &fixture.to_bytes(),
    );

    self
  }

  /// Adds a file that is not a descriptor at `levels\<level>\<reference>.thm`.
  pub fn with_unreadable_level_descriptor(self, level: &str, reference: &str) -> Self {
    self.write(
      &format!("levels/{level}/{}.thm", reference.replace('\\', "/")),
      b"not a thm",
    );

    self
  }

  /// Adds a file that is not a descriptor at `textures\<reference>.thm`.
  pub fn with_unreadable_descriptor(self, reference: &str) -> Self {
    self.write(&format!("textures/{}.thm", reference.replace('\\', "/")), b"not a thm");

    self
  }

  /// Adds a shader library with exactly these blenders at the root of the tree.
  pub fn with_shader_library(self, blenders: &[ShaderBlenderFixture]) -> Self {
    let bytes: Vec<u8> = ShaderLibraryFixture::library(blenders).expect("shader library is writable");

    self.write(XraySurfaceResolver::SHADER_LIBRARY_LOGICAL_PATH, &bytes);

    self
  }

  /// Adds a renderer script holding `source` where the engine looks for the script of `shader`.
  pub fn with_shader_script(self, shader: &str, source: &str) -> Self {
    self.write(&XraySurfaceScript::resolve_logical_path(shader), source.as_bytes());

    self
  }

  /// Adds a file that is not a library at the library's path.
  pub fn with_unreadable_shader_library(self) -> Self {
    self.write(XraySurfaceResolver::SHADER_LIBRARY_LOGICAL_PATH, b"not a library");

    self
  }

  /// Adds the three textures `texture_load` substitutes for missing ones.
  pub fn with_engine_dummies(self) -> Self {
    self
      .with_texture("ed\\ed_dummy_bump")
      .with_texture("ed\\ed_dummy_bump#")
      .with_texture("ed\\ed_not_existing_texture")
  }

  fn write(&self, relative: &str, bytes: &[u8]) {
    let path: PathBuf = self.root.join(relative);

    xrf_fs::create_dir_all(path.parent().expect("fixture file sits in a directory"))
      .expect("fixture directory is creatable");
    xrf_fs::write(&path, bytes).expect("fixture file is writable");
  }
}
