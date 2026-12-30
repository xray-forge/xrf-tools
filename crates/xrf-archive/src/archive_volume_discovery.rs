use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path_or;
use xrf_fs::walkdir::{DirEntry, Error as WalkError, WalkDir};

use crate::volume::ArchiveDescriptor;

/// Finds archive volumes and orders them for the project's merge.
pub(crate) struct ArchiveVolumeDiscovery;

impl ArchiveVolumeDiscovery {
  /// Lists the volumes at a path in merge order: a file is returned as is, a directory is walked to `depth`.
  pub(crate) fn discover(path: &Path, depth: usize) -> XrfResult<Vec<PathBuf>> {
    if path.is_file() {
      return Ok(vec![path.to_path_buf()]);
    }

    Self::collect_volumes(
      WalkDir::new(path)
        .max_depth(depth)
        .into_iter()
        .map(|entry| entry.map(DirEntry::into_path).map_err(Self::describe_walk_failure)),
    )
  }

  /// Keeps the volumes of walked entries in merge order, failing on the first entry the walk could not reach.
  fn collect_volumes(entries: impl IntoIterator<Item = XrfResult<PathBuf>>) -> XrfResult<Vec<PathBuf>> {
    let mut volumes: Vec<PathBuf> = Vec::new();

    for entry in entries {
      let path: PathBuf = entry?;

      if ArchiveDescriptor::is_volume_path(&path) {
        volumes.push(path);
      }
    }

    Self::sort_volumes(&mut volumes);

    Ok(volumes)
  }

  /// Converts a walk error, keeping its path and IO kind.
  fn describe_walk_failure(error: WalkError) -> XrfError {
    let at: String = format_path_or(error.path(), "an unnamed entry").to_string();

    match error.io_error() {
      Some(cause) => XrfError::io(format!("Unable to walk archive path {at}: {cause}"), cause.kind()),
      None => XrfError::invalid(format!("Unable to walk archive path {at}: {error}")),
    }
  }

  /// Sorts volumes in the order the engine registers them, the winning one last.
  fn sort_volumes(volumes: &mut [PathBuf]) {
    volumes.sort();
  }
}

#[cfg(test)]
mod tests {
  use std::io::ErrorKind;
  use std::path::PathBuf;

  use xrf_error::{XrfError, XrfResult};

  use super::ArchiveVolumeDiscovery;

  #[test]
  fn volumes_merge_in_the_order_the_engine_registers_them() {
    // The engine's `Recurse` sorts the entries of each directory by name and descends in that order, so a subdirectory
    // is read at the place its name sorts to. `patches` has no special priority.
    let mut volumes: [PathBuf; 5] = [
      PathBuf::from("/game/db/patches/xpatch_1.db"),
      PathBuf::from("/game/db/textures/textures.db0"),
      PathBuf::from("/game/db/configs.db0"),
      PathBuf::from("/game/db/textures.db0"),
      PathBuf::from("/game/db/addons/mod.db0"),
    ];

    ArchiveVolumeDiscovery::sort_volumes(&mut volumes);

    let order: Vec<&str> = volumes.iter().map(|it| it.to_str().expect("utf-8")).collect();

    assert_eq!(
      order,
      vec![
        "/game/db/addons/mod.db0",
        "/game/db/configs.db0",
        "/game/db/patches/xpatch_1.db",
        // A directory sorts before a file whose name it prefixes, as with `xr_strcmp`.
        "/game/db/textures/textures.db0",
        "/game/db/textures.db0",
      ]
    );
  }

  /// An unreadable descendant must fail the open instead of leaving out the volumes below it.
  #[test]
  fn discovery_fails_on_an_entry_the_walk_cannot_reach() {
    let entries: [XrfResult<PathBuf>; 3] = [
      Ok(PathBuf::from("/game/db/configs.db0")),
      Err(XrfError::io("locked", ErrorKind::PermissionDenied)),
      Ok(PathBuf::from("/game/db/textures.db0")),
    ];

    let error: XrfError = ArchiveVolumeDiscovery::collect_volumes(entries).expect_err("walk failure fails discovery");

    assert!(
      matches!(
        error,
        XrfError::Io {
          kind: ErrorKind::PermissionDenied,
          ..
        }
      ),
      "walk failure keeps its io kind, got {error}"
    );
  }

  #[test]
  fn discovery_keeps_the_volumes_among_walked_entries() -> XrfResult {
    let entries: [XrfResult<PathBuf>; 3] = [
      Ok(PathBuf::from("/game/db/textures.db0")),
      Ok(PathBuf::from("/game/db/readme.txt")),
      Ok(PathBuf::from("/game/db/configs.db0")),
    ];

    assert_eq!(
      ArchiveVolumeDiscovery::collect_volumes(entries)?,
      vec![
        PathBuf::from("/game/db/configs.db0"),
        PathBuf::from("/game/db/textures.db0")
      ]
    );

    Ok(())
  }

  /// Only Unix can make a directory the process cannot enter, and root ignores the mode, so such a run reports a skip.
  #[test]
  #[cfg(unix)]
  fn discovery_fails_on_an_unreadable_directory() -> XrfResult {
    use std::os::unix::fs::PermissionsExt;

    use xrf_testing::{GeneratedResources, TestSkip};

    use crate::archive_project::ArchiveProject;

    let root: PathBuf = GeneratedResources::path("archive_project_unreadable");
    let locked: PathBuf = root.join("locked");

    xrf_fs::create_dir_all(&locked)?;
    xrf_fs::write(root.join("configs.db0"), b"")?;
    xrf_fs::write(locked.join("textures.db0"), b"")?;
    xrf_fs::set_permissions(&locked, xrf_fs::Permissions::from_mode(0o000))?;

    let is_enforced: bool = xrf_fs::read_dir(&locked).is_err();
    let discovered: XrfResult<Vec<PathBuf>> = ArchiveProject::discover_volumes(&root);

    // Restored before asserting, so that a failure leaves no directory that cannot be removed.
    xrf_fs::set_permissions(&locked, xrf_fs::Permissions::from_mode(0o700))?;
    xrf_fs::remove_dir_all(&root)?;

    if is_enforced {
      assert!(
        discovered.is_err(),
        "an unreadable directory fails discovery instead of hiding the volume below it"
      );
    } else {
      TestSkip::report("this process reads a 0o000 directory, so the mode enforces nothing");
    }

    Ok(())
  }
}
