//! What the configuration's rules put in the archive and keep out of it, and what an excluded subtree is spared.

use std::path::PathBuf;

use xrf_archive::ArchiveProject;
use xrf_error::XrfError;
use xrf_ltx::Ltx;
use xrf_testing::HostFilesystem;

use crate::pack::config::{ArchivePackConfig, ArchivePackDirectory};
use crate::pack::tests::fixtures::{BINARY, CONFIG, create_config, open, pack, read};
use crate::pack::{ArchivePackResult, ArchivePacker};

#[test]
fn leaves_out_what_the_engine_rebuilds() {
  let (result, destination) = pack(
    "leaves_out_what_the_engine_rebuilds",
    &[
      ("configs\\system.ltx", CONFIG),
      ("readme.txt", b"notes"),
      ("textures\\lod\\lod_wall.dds", BINARY),
    ],
    |_| {},
  );
  let project: ArchiveProject = open(&destination);

  assert_eq!(result.files_total, 1, "only the config is packed");
  assert_eq!(result.files_skipped, 2);
  assert!(project.find_file("configs\\system.ltx").is_some());
  assert!(project.find_file("readme.txt").is_none());
}

/// A killed unpack leaves what it had staged: files beside those they were to replace, or one directory of them.
#[test]
fn leaves_out_what_an_unfinished_write_left() {
  let (result, destination) = pack(
    "leaves_out_what_an_unfinished_write_left",
    &[
      ("configs\\system.ltx", CONFIG),
      ("configs\\.system.ltx.xrf-tmp-4242-7", CONFIG),
      (".tree.xrf-tmp-4242-0\\configs\\system.ltx", CONFIG),
    ],
    |config| config.is_with_skip_list = false,
  );
  let project: ArchiveProject = open(&destination);

  assert_eq!((result.files_total, result.files_skipped), (1, 1));
  assert!(project.find_file("configs\\.system.ltx.xrf-tmp-4242-7").is_none());
}

#[test]
fn an_excluded_directory_does_not_reach_the_neighbour_it_shares_a_prefix_with() {
  let (result, destination) = pack(
    "an_excluded_directory_does_not_reach_the_neighbour_it_shares_a_prefix_with",
    &[
      ("configs\\system.ltx", CONFIG),
      ("configs\\weapons\\w_ak74.ltx", CONFIG),
      ("configs_backup\\system.ltx", CONFIG),
    ],
    |config| {
      // Spelled unlike the tree on disk, because the engine resolves a name either way.
      config.exclude_directories = vec![ArchivePackDirectory {
        path: String::from("Configs"),
        is_recursive: true,
      }];
    },
  );
  let project: ArchiveProject = open(&destination);

  assert_eq!(result.files_total, 1, "only the backup tree survives the rule");
  assert_eq!(read(&project, "configs_backup\\system.ltx"), CONFIG);

  for name in ["configs\\", "configs\\system.ltx", "configs\\weapons\\w_ak74.ltx"] {
    assert!(project.find_file(name).is_none(), "'{name}' is excluded");
  }
}

#[test]
fn an_exclusion_names_its_directory_however_its_separators_are_spelled() {
  const FILES: [(&str, &[u8]); 3] = [
    ("configs\\private\\draft.ltx", CONFIG),
    ("configs\\private_backup\\draft.ltx", CONFIG),
    ("configs\\public\\release.ltx", CONFIG),
  ];

  /// The files a packed set holds, sorted so two sets compare as lists.
  fn packed_files(scope: &str, configure: impl FnOnce(&mut ArchivePackConfig)) -> Vec<String> {
    let (_, destination) = pack(scope, &FILES, configure);
    let mut names: Vec<String> = open(&destination)
      .list_files()
      .filter(|entry| !entry.is_directory)
      .map(|entry| entry.name.to_string())
      .collect();

    names.sort();

    names
  }

  // The xrCompress dialect, whose import already spelled rules the way an archive names directories.
  let from_ltx: Vec<String> = packed_files("exclusion_spellings/ltx", |config| {
    *config = config
      .clone()
      .with_ltx(&Ltx::read_from_str("[exclude_folders]\nconfigs/private = true\n").expect("ltx parses"));
  });

  assert_eq!(
    from_ltx,
    ["configs\\private_backup\\draft.ltx", "configs\\public\\release.ltx"],
    "the directory is excluded and the sibling sharing its prefix is not"
  );

  // What JSON, the desktop packer and a direct call hand over unchanged.
  for (index, path) in [
    "configs/private",
    "configs\\private\\",
    "configs/private/",
    "\\configs\\private",
  ]
  .into_iter()
  .enumerate()
  {
    let packed: Vec<String> = packed_files(&format!("exclusion_spellings/{index}"), |config| {
      config.exclude_directories = vec![ArchivePackDirectory {
        path: String::from(path),
        is_recursive: true,
      }];
    });

    assert_eq!(packed, from_ltx, "'{path}' selects what the LTX rule does");
  }
}

/// A packed volume set is read as a complete build of what the configuration selected, so a source subtree the walk
/// cannot enumerate has to end the run. Filtered out, packing reported success over an archive silently missing
/// everything below the unreadable directory.
#[test]
fn refuses_to_pack_a_source_subtree_it_cannot_read() {
  let (config, destination) = create_config(
    "refuses_to_pack_a_source_subtree_it_cannot_read",
    &[
      ("configs\\system.ltx", CONFIG),
      ("scripts\\locked\\hidden.script", CONFIG),
    ],
  );
  let locked: PathBuf = config.source.join("scripts").join("locked");

  if !HostFilesystem::deny_listing(&locked) {
    return;
  }

  let result: Result<ArchivePackResult, XrfError> = ArchivePacker::pack(&config);

  // Restored before asserting, so a failed expectation still leaves a tree the next run can remove.
  HostFilesystem::allow_listing(&locked);

  assert!(
    result.is_err(),
    "an unreadable subtree is a packing failure, not an omission"
  );
  assert!(
    !destination.exists(),
    "and selection fails before anything is published"
  );
}

/// The other half of that rule: a subtree a recursive exclusion drops holds nothing that could be selected, so it is
/// never read at all and does not have to be readable for the rest of the tree to pack.
#[test]
fn does_not_read_a_recursively_excluded_subtree() {
  let (mut config, destination) = create_config(
    "does_not_read_a_recursively_excluded_subtree",
    &[
      ("configs\\system.ltx", CONFIG),
      ("scripts\\locked\\hidden.script", CONFIG),
    ],
  );
  let locked: PathBuf = config.source.join("scripts").join("locked");

  config.exclude_directories = vec![ArchivePackDirectory {
    path: String::from("scripts"),
    is_recursive: true,
  }];

  if !HostFilesystem::deny_listing(&locked) {
    return;
  }

  let result: Result<ArchivePackResult, XrfError> = ArchivePacker::pack(&config);

  HostFilesystem::allow_listing(&locked);

  assert_eq!(
    result.expect("the excluded subtree is never read").files_total,
    1,
    "only the configuration outside the rule is packed"
  );
  assert!(open(&destination).find_file("configs\\system.ltx").is_some());
}
