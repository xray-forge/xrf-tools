use std::path::{Path, PathBuf};

use xrf_editable_object::EditableObjectFile;
use xrf_error::XrfResult;
use xrf_job::JobHandle;
use xrf_math::Vector3d;
use xrf_object_rawdata::{LevelVisualGeometry, ObjectDecompiler, SurfaceDress};
use xrf_testing::{GeneratedResources, HostFilesystem};

use crate::level_object_library::LevelObjectLibrary;

fn write_object(path: &Path) -> XrfResult {
  let floor = [[
    Vector3d::new(0.0, 0.0, 0.0),
    Vector3d::new(0.0, 0.0, 1.0),
    Vector3d::new(1.0, 0.0, 0.0),
  ]];

  xrf_fs::create_dir_all(path.parent().expect("a directory"))?;
  ObjectDecompiler::decompile_level_geometry(&LevelVisualGeometry::of_triangles(
    "floor\\floor_tile",
    "default",
    &SurfaceDress::default(),
    &floor,
  ))?
  .object
  .write_to_path(&path)
}

fn references(library: &LevelObjectLibrary) -> Vec<&str> {
  library
    .get_entries()
    .iter()
    .map(|entry| entry.reference.as_str())
    .collect()
}

#[test]
fn lists_each_roots_objects_in_name_order_through_their_directories() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "order"))?;

  for name in ["b.object", "a\\z.OBJECT", "a\\b\\c.object", "detail\\grass.object"] {
    write_object(&root.join(name.replace('\\', "/")))?;
  }

  xrf_fs::write(root.join("notes.txt"), "not an object")?;

  let library: LevelObjectLibrary = LevelObjectLibrary::list(std::slice::from_ref(&root))?;

  assert_eq!(references(&library), ["a\\b\\c", "a\\z", "b", "detail\\grass"]);
  assert!(library.list_findings().is_empty());
  assert!(library.get_entries()[3].is_under("DETAIL"));
  assert!(!library.get_entries()[2].is_under("detail"));

  Ok(())
}

#[test]
fn records_each_object_that_does_not_read_once_with_why() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "unread"))?;

  write_object(&root.join("good.object"))?;
  xrf_fs::create_dir_all(root.join("props"))?;
  xrf_fs::write(root.join("props").join("broken.object"), b"not an object")?;

  let mut library: LevelObjectLibrary = LevelObjectLibrary::list(std::slice::from_ref(&root))?;
  let mut read: Vec<String> = Vec::new();

  for _ in 0..2 {
    library.read_each(
      &JobHandle::inert(),
      |_| true,
      |entry, _: EditableObjectFile| {
        read.push(entry.reference.clone());

        Ok(())
      },
    )?;
  }

  let findings = library.list_findings();

  assert_eq!(read, ["good", "good"]);
  assert_eq!(findings.len(), 1, "{findings:?}");
  assert_eq!(findings[0].object, "broken.object");
  // Under its root alone, so a sidecar holding the finding is the same wherever the library stands.
  assert_eq!(findings[0].file, "props\\broken.object");
  assert!(!findings[0].reason.is_empty());

  // A cancelled decompile stops the walk before the next object, rather than after the whole library.
  let cancelled: JobHandle = JobHandle::inert();

  cancelled.cancel();

  assert!(library.read_each(&cancelled, |_| true, |_, _| Ok(())).is_err());

  Ok(())
}

// A hand-made mod layout can hold one, and following it would walk forever.
#[test]
fn records_a_link_back_to_a_directory_above_it_rather_than_following_it() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "loop"))?;

  write_object(&root.join("props").join("crate.object"))?;

  if !HostFilesystem::link_directory(&root, &root.join("props").join("again")) {
    return Ok(());
  }

  let library: LevelObjectLibrary = LevelObjectLibrary::list(std::slice::from_ref(&root))?;
  let findings = library.list_findings();

  assert_eq!(references(&library), ["props\\crate"]);
  assert_eq!(findings.len(), 1, "{findings:?}");
  assert!(findings[0].reason.contains("links back to"), "{findings:?}");
  assert!(!findings[0].reason.contains(&*root.to_string_lossy()), "{findings:?}");

  Ok(())
}

// A junction a removed mod left behind.
#[test]
fn records_a_link_to_nothing_rather_than_failing() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "dangling"))?;
  let gone: PathBuf = root.join("gone");

  write_object(&root.join("props").join("crate.object"))?;
  xrf_fs::create_dir_all(&gone)?;

  if !HostFilesystem::link_directory(&gone, &root.join("props").join("removed_mod")) {
    return Ok(());
  }

  xrf_fs::remove_dir(&gone)?;

  let library: LevelObjectLibrary = LevelObjectLibrary::list(std::slice::from_ref(&root))?;
  let findings = library.list_findings();

  assert_eq!(references(&library), ["props\\crate"]);
  assert_eq!(findings.len(), 1, "{findings:?}");
  assert!(findings[0].reason.contains("links to nothing"), "{findings:?}");

  Ok(())
}

#[test]
fn refuses_a_root_that_is_not_a_directory() {
  assert!(LevelObjectLibrary::list(&[PathBuf::from("no/such/library")]).is_err());
}
