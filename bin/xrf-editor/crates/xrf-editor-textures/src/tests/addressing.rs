//! Texture naming: the reference of a file, the two files of a texture, and the reader that reaches it.

use std::path::{Path, PathBuf};

use xrf_material_xray_import::fixtures::FixtureTree;
use xrf_vfs::{XrayAsset, XrayAssetType, XraySearch};

use crate::describe::{TextureFiles, TextureSource};
use crate::tests::fixtures::{BASE, file_source, implied_root_tree, loose_directory, mount, search_over};

#[test]
fn a_file_source_is_named_inside_the_root_the_vfs_implies_for_it() {
  let tree: FixtureTree = implied_root_tree("file_source");
  let texture: PathBuf = tree.root().join("textures").join("ston").join("ston_beton05.dds");
  let descriptor: PathBuf = tree.root().join("textures").join("ston").join("ston_beton05.thm");

  assert_eq!(file_source(texture.clone()).to_reference().as_deref(), Some(BASE));
  assert_eq!(
    file_source(descriptor).to_reference().as_deref(),
    Some(BASE),
    "the descriptor beside a texture names the same texture"
  );
  assert_eq!(file_source(texture.clone()).physical_path(), Some(texture.as_path()));
  assert_eq!(
    TextureSource::Asset {
      reference: String::from(BASE),
    }
    .physical_path(),
    None
  );
}

#[test]
fn a_file_outside_any_root_or_outside_textures_names_no_reference() {
  let loose: FixtureTree = FixtureTree::new("textures_file_loose").with_texture(BASE);
  let rooted: FixtureTree = implied_root_tree("file_misplaced");

  assert_eq!(
    file_source(loose.root().join("textures").join("ston").join("ston_beton05.dds")).to_reference(),
    Some(String::from(BASE)),
    "a textures directory with no meshes beside it still names the files under it"
  );
  assert_eq!(
    file_source(rooted.root().join("meshes").join("ston_beton05.dds")).to_reference(),
    None,
    "a texture file outside the textures directory is named by no reference"
  );
  assert_eq!(
    file_source(Path::new("C:\\loose\\ston_beton05.dds").to_path_buf()).to_reference(),
    None,
    "a file under no root at all names none either, and is described from its own path instead"
  );
}

#[test]
fn a_source_naming_the_descriptor_still_answers_the_texture_beside_it() {
  // The user may pick the descriptor, but decoding has to read the texture beside it.
  let root: PathBuf = loose_directory("named_descriptor");
  let texture: PathBuf = root.join("wall.dds");
  let descriptor: PathBuf = root.join("wall.thm");

  assert_eq!(
    file_source(descriptor.clone()).to_texture_path(),
    Some(texture.clone()),
    "expect the descriptor's own path to answer the texture beside it"
  );
  assert_eq!(
    file_source(texture.clone()).to_texture_path(),
    Some(texture),
    "expect a texture to answer itself"
  );

  assert_eq!(
    file_source(descriptor.clone()).physical_path(),
    Some(descriptor.as_path()),
    "expect the named file to be reported as named, for anything centring roots or saying what was opened"
  );
}

#[test]
fn the_two_files_a_texture_is_are_named_from_either_half() {
  let root: PathBuf = loose_directory("texture_files");
  let texture: PathBuf = root.join("wall.dds");
  let descriptor: PathBuf = root.join("wall.thm");
  let expected: TextureFiles = TextureFiles {
    texture: texture.clone(),
    descriptor: descriptor.clone(),
  };

  assert_eq!(
    TextureFiles::of(&texture),
    expected,
    "expect a texture to name the pair"
  );
  assert_eq!(
    TextureFiles::of(&descriptor),
    expected,
    "expect a descriptor to name the same pair"
  );

  // Only the last dot starts the extension: `wall.v2` is a stem.
  assert_eq!(
    TextureFiles::of(&root.join("wall.v2.dds")).descriptor,
    root.join("wall.v2.thm"),
    "expect only the extension to be replaced"
  );

  assert_eq!(
    TextureFiles::of(&root.join("wall_bump#.dds")).descriptor,
    root.join("wall_bump#.thm"),
    "expect the companion's own name to survive being paired"
  );
}

#[test]
fn a_texture_is_read_by_its_reference_and_not_by_its_reference_as_a_path() {
  // A reference `ston\\ston_beton05` and the logical path `textures\\ston\\ston_beton05.dds` name one file, but a path
  // reader given the reference finds nothing.
  let tree: FixtureTree = FixtureTree::new("textures_read_by_reference").with_texture(BASE);
  let (vfs, id) = mount(&tree);
  let search: XraySearch = search_over(vfs, id);
  let resolved: Option<XrayAsset> = search
    .resolve(XrayAssetType::Dds, BASE)
    .expect("reference resolves")
    .into_asset();

  assert!(
    resolved.is_some_and(|asset| search.read_asset(&asset).is_ok()),
    "expect an engine reference to reach the file it names"
  );
  assert!(
    search.read(BASE).is_err(),
    "expect a reference read as a logical path to resolve to nothing, which is what made this worth pinning"
  );

  assert!(search.read("textures\\ston\\ston_beton05.dds").is_ok());
}
