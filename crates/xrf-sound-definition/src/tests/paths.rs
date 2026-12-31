use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayLogicalPath, XrayLookupScope, XraySearch, XrayVfs};

use crate::SoundPaths;

/// Mounts the trees of a mod and of the game it changes, in this order, with empty `files` in each.
fn mount(name: &str, files: [&[&str]; 2]) -> XrfResult<XraySearch> {
  let mut vfs: XrayVfs = XrayVfs::new();
  let mut roots: Vec<(&str, XrayLookupScope)> = Vec::new();

  for (root, files) in ["mod", "game"].into_iter().zip(files) {
    let files: Vec<(&str, &str)> = files.iter().map(|path| (*path, "")).collect();
    let directory: PathBuf = GeneratedTree::fill(&format!("sound_paths/{name}/{root}"), &files)?;

    roots.push((root, XrayLookupScope::only([vfs.mount_directory("", &directory)?])));
  }

  Ok(roots.into_iter().fold(XraySearch::new(vfs), |search, (root, scope)| {
    search.with_search_path(root, scope)
  }))
}

/// Returns the root and the path of the file that plays as `shot`.
fn find(search: &XraySearch) -> XrfResult<Option<String>> {
  Ok(SoundPaths::new("Weapons/Shot")?.find(search).map(|asset| {
    let file: PathBuf = asset.to_physical_path().expect("a loose file");
    let is_of_mod: bool = file.components().any(|it| it.as_os_str() == "mod");

    format!(
      "{} {}",
      if is_of_mod { "mod" } else { "game" },
      asset.get_logical_path().as_str()
    )
  }))
}

#[test]
fn a_file_has_the_name_that_finds_it() -> XrfResult {
  for (path, expected) in [
    ("sounds\\weapons\\shot.v2.OGG", Some("weapons\\shot.v2")),
    ("sounds\\shot.flac", Some("shot")),
    ("sounds\\shot.thm", None),
    ("sounds\\.ogg", None),
    ("sounds\\weapons\\.ogg", None),
    ("sounds\\weapons\\..ogg", None),
    ("textures\\shot.ogg", None),
  ] {
    assert_eq!(SoundPaths::find_name(&XrayLogicalPath::new(path)?), expected, "{path}");
  }

  Ok(())
}

#[test]
fn the_root_decides_before_the_format() -> XrfResult {
  const WAVE: &str = "sounds/weapons/shot.wav";
  const FLAC: &str = "sounds/weapons/shot.flac";
  const OGG: &str = "sounds/weapons/shot.ogg";

  for (name, files, expected) in [
    (
      "ogg_over_wave",
      [&[OGG][..], &[WAVE][..]],
      Some("mod sounds\\weapons\\shot.ogg"),
    ),
    (
      "wave_over_ogg",
      [&[WAVE], &[OGG]],
      Some("mod sounds\\weapons\\shot.wav"),
    ),
    (
      "both_in_one",
      [&[], &[OGG, WAVE]],
      Some("game sounds\\weapons\\shot.wav"),
    ),
    (
      "ogg_over_flac",
      [&[OGG], &[FLAC]],
      Some("mod sounds\\weapons\\shot.ogg"),
    ),
    (
      "flac_beside_ogg",
      [&[], &[OGG, FLAC]],
      Some("game sounds\\weapons\\shot.flac"),
    ),
    (
      "wave_beside_flac",
      [&[], &[FLAC, WAVE]],
      Some("game sounds\\weapons\\shot.wav"),
    ),
    ("only_ogg", [&[], &[OGG]], Some("game sounds\\weapons\\shot.ogg")),
    ("neither", [&["sounds/weapons/shot.ltx"], &[]], None),
  ] {
    assert_eq!(find(&mount(name, files)?)?.as_deref(), expected, "{name}");
  }

  Ok(())
}

#[test]
fn a_name_that_is_no_path_has_none() {
  assert!(SoundPaths::new("..\\shot").is_err());
}

#[test]
fn a_full_path_is_that_file_alone() -> XrfResult {
  let search: XraySearch = mount(
    "full",
    [
      &["sounds/weapons/shot.wav"],
      &["sounds/weapons/shot.ogg", "weapons/shot.ogg"],
    ],
  )?;
  let find = |sound: &str| -> XrfResult<Option<String>> {
    Ok(
      SoundPaths::new(sound)?
        .find(&search)
        .map(|asset| asset.get_logical_path().as_str().to_owned()),
    )
  };

  assert_eq!(
    find("Sounds/Weapons/Shot.ogg")?.as_deref(),
    Some("sounds\\weapons\\shot.ogg")
  );
  assert_eq!(find("sounds\\weapons\\lost.ogg")?, None);

  assert!(SoundPaths::is_file("sounds\\weapons\\shot.flac"));

  for name in [
    "weapons\\shot.ogg",
    "sounds\\weapons\\shot",
    "soundscape\\shot.ogg",
    "..\\sounds\\shot.ogg",
  ] {
    assert!(!SoundPaths::is_file(name), "{name}");
  }

  Ok(())
}
