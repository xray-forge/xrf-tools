use std::fmt;
use std::fmt::{Debug, Formatter};
use std::ops::Bound;
use std::path::Path;

use xrf_archive::{ArchiveDataRoot, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveOpenVolumes, ArchiveProject};
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::asset::{XrayAsset, XrayAssetContainer};
use crate::path::{XrayLogicalPath, XrayPathCollision, is_component_prefix};
use crate::search::{XrayShadowedCopy, XrayShadowingEntry};
use crate::source::archive::{IndexKey, XrayArchiveIndex};
use crate::source::{XrayAssetSource, XrayOutsideEntries, XraySourceKind, label_from_path};

/// Mounts an archive volume set as a read-only asset source.
pub struct XrayArchiveSource {
  label: String,
  project: ArchiveProject,
  /// Normalized logical path to the position, in the project's [`ArchiveProject::list_entries`], of the copy that
  /// answers for it.
  entries: BTreeMap<String, u32>,
  collisions: Vec<XrayPathCollision>,
  /// Copies a later volume overrode, in engine-path order.
  shadowed: Vec<XrayShadowedCopy>,
  /// Files registered outside the gamedata directory, per volume in merge order.
  outside: Vec<XrayOutsideEntries>,
}

impl XrayArchiveSource {
  /// Opens a volume set or single volume at `path`, with gamedata at `gamedata`.
  ///
  /// # Errors
  ///
  /// Returns an error when the path holds no volume or a volume cannot be read.
  pub fn read(path: impl AsRef<Path>) -> XrfResult<Self> {
    Self::read_within(path, &ArchiveDataRoot::default())
  }

  /// Opens a volume set or single volume at `path`, with gamedata at `data_root`.
  pub(crate) fn read_within(path: impl AsRef<Path>, data_root: &ArchiveDataRoot) -> XrfResult<Self> {
    let path: &Path = path.as_ref();
    let source: Self = Self::from_project(ArchiveProject::new_shallow(path)?, label_from_path(path), data_root);

    log::info!(
      "Mounted {} archive entries from {}",
      source.entries.len(),
      format_path(path)
    );

    if !source.outside.is_empty() {
      log::warn!(
        "{} archive entries of {} register outside gamedata, where no lookup reaches them",
        source.outside.iter().map(|outside| outside.count).sum::<usize>(),
        format_path(path)
      );
    }

    Ok(source)
  }

  /// Returns every engine path with several copies, and every unreachable copy, by project name, including files
  /// outside gamedata behind `$fs_root$\`.
  pub fn describe_overrides_of(project: &ArchiveProject) -> (Vec<XrayShadowingEntry>, Vec<XrayPathCollision>) {
    let index: XrayArchiveIndex = XrayArchiveIndex::build(project, &IndexKey::Name);
    let mut overrides: Vec<XrayShadowingEntry> = Vec::new();

    // `shadowed` is already ordered by engine path, so the copies of one path arrive together and in precedence order.
    for copy in index.shadowed {
      let logical_path: &str = copy.asset.get_logical_path().as_str();

      match overrides.last_mut() {
        Some(previous) if previous.get_logical_path() == logical_path => previous.shadowed.push(copy),
        _ => {
          let Some(winner) = index
            .entries
            .get(logical_path)
            .and_then(|position| project.get_entry(*position))
          else {
            continue;
          };

          let asset: XrayAsset = XrayAsset::new(
            XrayLogicalPath::from_normalized(logical_path.to_string()),
            XrayArchiveIndex::resolve_volume_container(project, winner.volume),
          );
          let mut entry: XrayShadowingEntry = XrayShadowingEntry::new(asset, winner.size_real);

          entry.shadowed.push(copy);
          overrides.push(entry);
        }
      }
    }

    (overrides, index.collisions)
  }

  /// Keys an already-read volume set by engine identity.
  fn from_project(project: ArchiveProject, label: String, data_root: &ArchiveDataRoot) -> Self {
    let XrayArchiveIndex {
      entries,
      collisions,
      shadowed,
      outside,
    } = XrayArchiveIndex::build(&project, &IndexKey::Logical(data_root));

    Self {
      label,
      project,
      entries,
      collisions,
      shadowed,
      outside,
    }
  }

  /// The merged volume set behind this source, for consumers that need descriptor-level detail.
  pub fn get_project(&self) -> &ArchiveProject {
    &self.project
  }

  /// Every engine identity under a component prefix, or all of them, with its row's position.
  fn list_positions<'a>(&'a self, prefix: Option<&'a str>) -> Box<dyn Iterator<Item = (&'a String, &'a u32)> + 'a> {
    let Some(prefix) = prefix else {
      return Box::new(self.entries.iter());
    };

    // Ordered keys put everything under a prefix in one run starting at it, so a listing reads its own subtree
    // instead of every entry the volume set holds.
    Box::new(
      self
        .entries
        .range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
        .take_while(move |(path, _)| path.starts_with(prefix))
        .filter(move |(path, _)| is_component_prefix(path, prefix)),
    )
  }

  /// The copy that answers for a normalized logical path, read through its position in the project.
  fn find_entry(&self, path: &str) -> Option<&ArchiveFileDescriptor> {
    self
      .entries
      .get(path)
      .and_then(|position| self.project.get_entry(*position))
  }

  /// [`Self::find_entry`] for a read, with the entry's own volume opened for it: a read costs one open however many
  /// volumes the set holds.
  ///
  /// # Errors
  ///
  /// Returns a not-found error for a path the set does not hold, which lets a caller fall back rather than fail, and an
  /// IO error when the volume cannot be opened.
  fn open_entry(&self, path: &str) -> XrfResult<(ArchiveOpenVolumes<'_>, &ArchiveFileDescriptor)> {
    let entry: &ArchiveFileDescriptor = self
      .find_entry(path)
      .ok_or_else(|| XrfError::not_found(format!("no archive entry '{path}' in {}", self.label)))?;

    Ok((self.project.open_volume_of(entry)?, entry))
  }
}

/// Written by hand rather than derived, because a derived one would print the whole name table - 17,188 assets for
/// The extended tree's texture volumes alone. What identifies a mount is which volume set it is and how much it holds.
impl Debug for XrayArchiveSource {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("XrayArchiveSource")
      .field("label", &self.label)
      .field("root", &self.project.get_root())
      .field("entries", &self.entries.len())
      .finish()
  }
}

impl XrayAssetSource for XrayArchiveSource {
  fn get_label(&self) -> &str {
    &self.label
  }

  fn get_kind(&self) -> XraySourceKind {
    XraySourceKind::Archive
  }

  /// Always false. Writing into a volume is out of scope; a caller wanting to change an archived asset writes a loose
  /// override instead.
  fn is_writable(&self) -> bool {
    false
  }

  fn get_root_path(&self) -> &Path {
    self.project.get_root()
  }

  fn contains(&self, path: &str) -> bool {
    self.entries.contains_key(path)
  }

  /// Names the volume the entry sits in, not the set's root: a directory-mounted set answers for many volumes, and a
  /// caller comparing two copies of one path needs to see which files they are.
  fn locate(&self, path: &str) -> Option<XrayAssetContainer> {
    self
      .find_entry(path)
      .map(|entry| XrayArchiveIndex::resolve_volume_container(&self.project, entry.volume))
  }

  fn read(&self, path: &str) -> XrfResult<Vec<u8>> {
    let (volumes, entry): (ArchiveOpenVolumes<'_>, &ArchiveFileDescriptor) = self.open_entry(path)?;

    volumes.read_bytes(entry)
  }

  /// Decodes a large LZ4 entry's blocks on the pool's workers; every other entry reads as [`Self::read`] reads it.
  fn read_parallel(&self, path: &str) -> XrfResult<Vec<u8>> {
    let (volumes, entry): (ArchiveOpenVolumes<'_>, &ArchiveFileDescriptor) = self.open_entry(path)?;

    volumes.read_bytes_parallel(entry)
  }

  fn read_verified(&self, path: &str) -> XrfResult<Vec<u8>> {
    let (volumes, entry): (ArchiveOpenVolumes<'_>, &ArchiveFileDescriptor) = self.open_entry(path)?;

    volumes.read_verified(entry)
  }

  /// Reads no more of the volume than the start lies in, except of an LZO entry, which is compressed whole.
  fn read_head(&self, path: &str, count: usize) -> XrfResult<Vec<u8>> {
    let (volumes, entry): (ArchiveOpenVolumes<'_>, &ArchiveFileDescriptor) = self.open_entry(path)?;
    let size: usize = usize::try_from(entry.size_real).map_or(count, |size| size.min(count));
    let mut head: Vec<u8> = vec![0; size];

    volumes.read_range(entry, 0, &mut head)?;

    Ok(head)
  }

  /// Answers from the volume's name table, so no entry is decompressed to learn its size.
  fn get_size(&self, path: &str) -> Option<u64> {
    self.find_entry(path).map(|entry| entry.size_real)
  }

  /// Answers from the keyed name table, which already folded away directory records and unreachable duplicates.
  fn count_entries(&self) -> usize {
    self.entries.len()
  }

  /// The set's volumes as [`ArchiveProject`] merged them, so the last one is the one that won a shared name.
  fn list_volumes(&self) -> &[ArchiveDescriptor] {
    self.project.list_archives()
  }

  /// Answers from the volume's name table, which is where the packer recorded it and where the engine reads it back.
  fn get_recorded_crc(&self, path: &str) -> Option<u32> {
    self.find_entry(path).map(|entry| entry.crc)
  }

  fn list_entries<'a>(&'a self, prefix: Option<&'a str>) -> Box<dyn Iterator<Item = String> + 'a> {
    Box::new(self.list_positions(prefix).map(|(path, _)| path.clone()))
  }

  fn list_located_entries<'a>(
    &'a self,
    prefix: Option<&'a str>,
  ) -> Box<dyn Iterator<Item = (String, XrayAssetContainer)> + 'a> {
    // Positions come with the keys, so each container is read off its row rather than found again by name.
    Box::new(self.list_positions(prefix).filter_map(|(path, position)| {
      let entry: &ArchiveFileDescriptor = self.project.get_entry(*position)?;

      Some((
        path.clone(),
        XrayArchiveIndex::resolve_volume_container(&self.project, entry.volume),
      ))
    }))
  }

  fn get_collisions(&self) -> &[XrayPathCollision] {
    &self.collisions
  }

  fn list_shadowed(&self) -> &[XrayShadowedCopy] {
    &self.shadowed
  }

  fn list_outside(&self) -> &[XrayOutsideEntries] {
    &self.outside
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};
  use std::sync::Arc;

  use xrf_archive::{
    ArchiveBlockTable, ArchiveDataRoot, ArchiveDescriptor, ArchiveEntryCoding, ArchiveFileDescriptor, ArchiveProject,
    ArchiveVolumeContents, ArchiveVolumeFormat, XrfdbEncoder, XrfdbPayload, XrfdbVolumeWriter,
  };
  use xrf_job::testing::create_test_pool;
  use xrf_testing::GeneratedResources;

  use super::XrayArchiveSource;
  use crate::asset::XrayAssetContainer;
  use crate::mount::FsgameFile;
  use crate::path::{XrayCollisionSite, XrayLogicalPath, XrayPathCollision};
  use crate::search::XrayShadowedCopy;
  use crate::source::{XrayAssetSource, XrayOutsideEntries};

  const BASE: &str = "C:\\game\\db\\base.db0";
  const PATCH: &str = "C:\\game\\db\\patch.db1";

  /// A merged name table, as [`ArchiveProject`] hands one over: volumes in merge order, entries keyed as authored.
  fn project(volumes: &[&str], files: &[(&str, &str, u64)]) -> ArchiveProject {
    project_mounted_at(volumes, &vec!["gamedata\\"; volumes.len()], files)
  }

  /// Merges the cases the way [`ArchiveProject`] does, its volumes mounted at `mount_prefixes` in `volumes` order.
  fn project_mounted_at(volumes: &[&str], mount_prefixes: &[&str], files: &[(&str, &str, u64)]) -> ArchiveProject {
    // Cases name their volume, which reads better than a position; each volume's rows keep the order the cases list
    // them in, which is the order of their rows, however a case interleaves its volumes.
    let contents: Vec<ArchiveVolumeContents> = volumes
      .iter()
      .zip(mount_prefixes)
      .map(|(volume, mount_prefix)| ArchiveVolumeContents {
        descriptor: ArchiveDescriptor {
          created_at: None,
          entries: 0,
          format: ArchiveVolumeFormat::Db,
          modified_at: None,
          output_root_path: PathBuf::from("gamedata"),
          mount_prefix: String::from(*mount_prefix),
          path: PathBuf::from(*volume),
          size_compressed: 0,
          size_real: 0,
        },
        entries: files
          .iter()
          .filter(|(owner, _, _)| owner == volume)
          .map(|(_, name, size)| ArchiveFileDescriptor::new(0, Arc::from(*name), 0, *size, *size))
          .collect(),
        blocks: ArchiveBlockTable::default(),
      })
      .collect();

    ArchiveProject::from_volumes(contents, PathBuf::from("C:\\game\\db")).expect("the cases merge")
  }

  fn source(volumes: &[&str], files: &[(&str, &str, u64)]) -> XrayArchiveSource {
    XrayArchiveSource::from_project(project(volumes, files), String::from("db"), &ArchiveDataRoot::default())
  }

  /// Asserts a container names the volume file a copy sits in, rather than the set's root.
  fn assert_container(container: &XrayAssetContainer, expected_volume: &str) {
    match container {
      XrayAssetContainer::Archive { path } => assert_eq!(path, Path::new(expected_volume)),
      XrayAssetContainer::Directory { root, .. } => panic!("archived copy expected, got loose {}", root.display()),
    }
  }

  /// Asserts a site names one authored entry of one volume.
  fn assert_site(site: &XrayCollisionSite, expected_volume: &str, expected_name: &str) {
    match site {
      XrayCollisionSite::Archived { volume, name } => {
        assert_eq!(volume, Path::new(expected_volume));
        assert_eq!(name, expected_name);
      }
      XrayCollisionSite::Loose(path) => panic!("archived entry expected, got loose {}", path.display()),
    }
  }

  #[test]
  fn a_head_is_read_without_the_rest_and_a_verified_read_checks_it_all() {
    let path: PathBuf = GeneratedResources::path("xray_archive_source/head.xrfdb");
    let contents: Vec<u8> = (0..4000u32).flat_map(|value| (value * value).to_le_bytes()).collect();

    xrf_fs::create_dir_all(path.parent().expect("a parent")).expect("scratch root");

    let mut writer: XrfdbVolumeWriter = XrfdbVolumeWriter::create(&path, "gamedata\\").expect("volume opens");
    let payload: XrfdbPayload = XrfdbPayload::new_raw(contents.clone());

    writer.write_entry("noise.ogg", &payload).expect("entry writes");
    writer.finish().expect("volume closes");

    let source: XrayArchiveSource = XrayArchiveSource::read(&path).expect("volume opens");

    assert_eq!(source.read_head("noise.ogg", 8).expect("a head"), &contents[..8]);
    assert_eq!(source.read_head("noise.ogg", usize::MAX).expect("a whole"), contents);
    assert_eq!(source.read_verified("noise.ogg").expect("a checked read"), contents);

    // The payload's last byte changes: the head never reaches it and a checked read must.
    let mut bytes: Vec<u8> = xrf_fs::read(&path).expect("volume reads");
    let last: usize = bytes
      .windows(contents.len())
      .position(|window| window == contents)
      .expect("a raw payload")
      + contents.len()
      - 1;

    bytes[last] ^= 1;
    xrf_fs::write(&path, bytes).expect("damage writes");

    assert_eq!(source.read_head("noise.ogg", 8).expect("a head"), &contents[..8]);
    assert!(source.read_verified("noise.ogg").is_err());
  }

  #[test]
  fn a_large_compressed_entry_reads_the_same_on_every_worker() {
    let path: PathBuf = GeneratedResources::path("xray_archive_source/parallel.xrfdb");
    // Text LZ4 shrinks, over enough blocks for the read to take several workers.
    let contents: Vec<u8> = "configs\\system.ltx = 1\n".repeat(80_000).into_bytes();

    xrf_fs::create_dir_all(path.parent().expect("a parent")).expect("scratch root");

    let mut writer: XrfdbVolumeWriter = XrfdbVolumeWriter::create(&path, "gamedata\\").expect("volume opens");
    let payload: XrfdbPayload = XrfdbEncoder::new().encode(contents.clone());

    assert_eq!(payload.get_coding(), ArchiveEntryCoding::Lz4);

    writer.write_entry("level.geom", &payload).expect("entry writes");
    writer.finish().expect("volume closes");

    let source: XrayArchiveSource = XrayArchiveSource::read(&path).expect("volume opens");
    let read: Vec<u8> = create_test_pool(4).install(|| source.read_parallel("level.geom").expect("a parallel read"));

    assert!(read == contents);
    assert!(source.read_parallel("missing.geom").is_err());
  }

  #[test]
  fn a_later_volume_overrides_a_case_folded_entry_rather_than_colliding() {
    // Volume order beats the name tiebreak, so a patch overrides `Textures\A.DDS` exactly as it overrides
    // `textures\a.dds` - otherwise a patch would win or lose by how the two happened to be spelled.
    let source: XrayArchiveSource = source(
      &[BASE, PATCH],
      &[(BASE, "textures\\a.dds", 10), (PATCH, "Textures\\A.DDS", 20)],
    );

    assert_eq!(
      source.get_size("textures\\a.dds"),
      Some(20),
      "the patch volume answers, though its name sorts first"
    );

    assert!(
      source.get_collisions().is_empty(),
      "an override is not an authoring error"
    );

    let shadowed: &[XrayShadowedCopy] = source.list_shadowed();

    assert_eq!(shadowed.len(), 1);
    assert_eq!(shadowed[0].asset.get_logical_path().as_str(), "textures\\a.dds");
    assert_eq!(shadowed[0].size, 10, "the base copy, which is what the patch buried");
    assert_container(shadowed[0].asset.get_container(), BASE);
  }

  #[test]
  fn a_later_volume_overrides_an_identically_spelled_entry() {
    // The ordinary patch, and the case that was invisible: the merged name table keeps one row, so without the
    // displaced descriptor nothing anywhere could say the base copy had ever existed.
    let source: XrayArchiveSource = source(
      &[BASE, PATCH],
      &[(BASE, "configs\\system.ltx", 10), (PATCH, "configs\\system.ltx", 20)],
    );

    assert_eq!(source.get_size("configs\\system.ltx"), Some(20));
    assert!(source.get_collisions().is_empty());

    let shadowed: &[XrayShadowedCopy] = source.list_shadowed();

    assert_eq!(shadowed.len(), 1);
    assert_eq!(shadowed[0].asset.get_logical_path().as_str(), "configs\\system.ltx");
    assert_eq!(shadowed[0].size, 10);
    assert_container(shadowed[0].asset.get_container(), BASE);
  }

  #[test]
  fn a_copy_is_unreachable_only_behind_one_from_its_own_volume() {
    // Three copies of one identity: the patch wins, the base copy behind it is an override, and the base copy of the
    // earlier row is unreachable, overwritten inside its own volume before the patch was read.
    let source: XrayArchiveSource = source(
      &[BASE, PATCH],
      &[
        (BASE, "textures\\a.dds", 10),
        (BASE, "Textures\\A.DDS", 11),
        (PATCH, "textures\\a.dds", 20),
      ],
    );

    assert_eq!(source.get_size("textures\\a.dds"), Some(20));

    let shadowed: &[XrayShadowedCopy] = source.list_shadowed();

    assert_eq!(shadowed.len(), 1, "the base copy the patch buried");
    assert_eq!(
      shadowed[0].size, 11,
      "the base volume's later row, which its earlier one lost to"
    );

    let collisions: &[XrayPathCollision] = source.get_collisions();

    assert_eq!(collisions.len(), 1, "the pair authored twice inside the base volume");
    assert_site(&collisions[0].kept, BASE, "Textures\\A.DDS");
    assert_site(&collisions[0].unreachable, BASE, "textures\\a.dds");
  }

  #[test]
  fn the_later_row_wins_inside_one_volume() {
    // `CLocatorAPI::Register` reads a volume's rows in order and overwrites a path it already holds.
    let source: XrayArchiveSource = source(&[BASE], &[(BASE, "Textures\\A.DDS", 10), (BASE, "textures\\a.dds", 20)]);

    assert_eq!(source.get_size("textures\\a.dds"), Some(20));

    let collisions: &[XrayPathCollision] = source.get_collisions();

    assert_eq!(collisions.len(), 1);
    assert_site(&collisions[0].kept, BASE, "textures\\a.dds");
    assert_site(&collisions[0].unreachable, BASE, "Textures\\A.DDS");
  }

  #[test]
  fn the_later_row_wins_inside_one_volume_whatever_the_names_sort_as() {
    // `CLocatorAPI::Register` folds case and overwrites what it holds, so of two spellings one volume lists, the later
    // row answers - here the one whose name sorts first.
    let source: XrayArchiveSource = source(&[BASE], &[(BASE, "textures\\a.dds", 10), (BASE, "Textures\\A.DDS", 20)]);

    assert_eq!(source.get_size("textures\\a.dds"), Some(20));

    let collisions: &[XrayPathCollision] = source.get_collisions();

    assert_eq!(collisions.len(), 1);
    assert_site(&collisions[0].kept, BASE, "Textures\\A.DDS");
    assert_site(&collisions[0].unreachable, BASE, "textures\\a.dds");
  }

  #[test]
  fn the_winner_does_not_depend_on_name_table_iteration_order() {
    // The defect this pins: two `HashMap`s over the same keys iterate differently, so a fold that let insertion order
    // decide answered from a different volume run to run.
    for _ in 0..16 {
      let source: XrayArchiveSource = source(
        &[BASE, PATCH],
        &[
          (BASE, "textures\\a.dds", 10),
          (PATCH, "Textures\\A.DDS", 20),
          (BASE, "textures\\b.dds", 30),
          (BASE, "configs\\system.ltx", 40),
        ],
      );

      assert_eq!(source.get_size("textures\\a.dds"), Some(20));
      assert!(source.get_collisions().is_empty());
      assert_eq!(source.list_shadowed().len(), 1);
    }
  }

  #[test]
  fn a_name_table_that_does_not_fold_reports_nothing() {
    let source: XrayArchiveSource = source(
      &[BASE, PATCH],
      &[
        (BASE, "textures\\a.dds", 10),
        (PATCH, "textures\\b.dds", 20),
        (BASE, "configs\\system.ltx", 30),
      ],
    );

    assert!(source.get_collisions().is_empty());
    assert_eq!(source.list_entries(None).count(), 3);
  }

  #[test]
  fn a_prefix_lists_its_own_subtree_on_component_boundaries() {
    // `configs-old` and `configs.ltx` sort between `configs` and `configs\`, inside the range a listing walks, and
    // `configs_backup` sorts after it.
    let source: XrayArchiveSource = source(
      &[BASE],
      &[
        (BASE, "configs\\system.ltx", 10),
        (BASE, "configs\\items\\ammo.ltx", 20),
        (BASE, "configs-old\\system.ltx", 30),
        (BASE, "configs.ltx", 40),
        (BASE, "configs_backup\\system.ltx", 50),
        (BASE, "textures\\a.dds", 60),
      ],
    );

    let mut configs: Vec<String> = source.list_entries(Some("configs")).collect();

    configs.sort();

    assert_eq!(configs, vec!["configs\\items\\ammo.ltx", "configs\\system.ltx"]);
    assert_eq!(source.list_entries(Some("configs\\items")).count(), 1);
    assert_eq!(source.list_entries(Some("sounds")).count(), 0);
    assert_eq!(source.list_entries(None).count(), 6);
  }

  /// Creates a set whose volumes use `mount_prefixes`, in `volumes` order.
  fn source_mounted_at(
    volumes: &[&str],
    mount_prefixes: &[&str],
    files: &[(&str, &str, u64)],
    data_root: &ArchiveDataRoot,
  ) -> XrayArchiveSource {
    XrayArchiveSource::from_project(
      project_mounted_at(volumes, mount_prefixes, files),
      String::from("db"),
      data_root,
    )
  }

  #[test]
  fn a_project_lists_every_entry_where_the_vfs_mounts_it() {
    // The project names an entry against the default gamedata and a mount answers for it through the same root: the
    // two must agree on every entry, or the explorer lists a file at a path no lookup answers.
    let prefixes: [&str; 10] = [
      "gamedata\\",
      "GameData\\",
      "gamedata",
      "gamedata\\configs\\",
      "gamedata\\configs",
      "game",
      "",
      "levels\\",
      "gamedata\\\\",
      "gamedatax\\",
    ];
    let names: [&str; 14] = [
      "configs\\\\system.ltx",
      "configs\\system.ltx",
      "data\\configs\\system.ltx",
      "gamedata\\configs\\system.ltx",
      "Gamedata\\configs\\system.ltx",
      "bin\\xrcore.dll",
      "\\configs\\system.ltx",
      "system.ltx",
      "",
      "configs\\..\\system.ltx",
      "configs\\a:b.ltx",
      "bin/xrcore.dll",
      "gamedata/configs/system.ltx",
      "Данные\\система.ltx",
    ];

    for prefix in prefixes {
      for authored in names {
        let project: ArchiveProject = project_mounted_at(&[BASE], &[prefix], &[(BASE, authored, 1)]);
        let listed: String = project.list_archives()[0].join_entry_name(authored).into_owned();
        let source: XrayArchiveSource =
          XrayArchiveSource::from_project(project, String::from("db"), &ArchiveDataRoot::default());
        let mounted: Vec<String> = source.list_entries(None).collect();

        match mounted.as_slice() {
          [identity] => assert_eq!(
            XrayLogicalPath::normalize(&listed).ok().as_ref(),
            Some(identity),
            "'{prefix}' + '{authored}' is listed as '{listed}'"
          ),
          [] => assert!(
            listed.starts_with(ArchiveDescriptor::FS_ROOT_ALIAS),
            "'{prefix}' + '{authored}' is listed as '{listed}' and mounted nowhere"
          ),
          more => panic!("one entry mounted as {more:?}"),
        }

        // What no lookup spells lies nowhere, so it is never reported as outside gamedata, where something might.
        if !source.list_outside().is_empty() {
          let registered: &str = listed
            .strip_prefix(ArchiveDescriptor::FS_ROOT_ALIAS)
            .and_then(|path| path.strip_prefix('\\'))
            .unwrap_or(&listed);

          assert!(
            ArchiveDataRoot::is_spelled(registered),
            "'{prefix}' + '{authored}' registers at '{registered}', which no lookup spells, yet is reported outside"
          );
        }
      }
    }
  }

  #[test]
  fn a_volume_at_the_fs_root_mounts_each_entry_where_it_registers() {
    // Decided per entry: one volume can hold names on both sides of the gamedata directory.
    let source: XrayArchiveSource = source_mounted_at(
      &[BASE],
      &[""],
      &[
        (BASE, "gamedata\\configs\\system.ltx", 10),
        (BASE, "bin\\xrcore.dll", 20),
        (BASE, "levels\\l01_escape\\level", 30),
      ],
      &ArchiveDataRoot::default(),
    );

    assert_eq!(source.get_size("configs\\system.ltx"), Some(10));
    assert_eq!(source.count_entries(), 1);
    assert_eq!(
      source.list_outside(),
      &[XrayOutsideEntries {
        volume: PathBuf::from(BASE),
        count: 2,
        directories: vec![String::from("bin"), String::from("levels")],
      }]
    );
  }

  #[test]
  fn an_entry_point_without_a_trailing_separator_mounts_nothing_in_gamedata() {
    // The engine joins `gamedata` and `configs\system.ltx` into `gamedataconfigs\system.ltx`.
    let source: XrayArchiveSource = source_mounted_at(
      &[BASE],
      &["gamedata"],
      &[(BASE, "configs\\system.ltx", 10)],
      &ArchiveDataRoot::default(),
    );

    assert_eq!(source.get_size("configs\\system.ltx"), None);
    assert_eq!(
      source.list_outside(),
      &[XrayOutsideEntries {
        volume: PathBuf::from(BASE),
        count: 1,
        directories: vec![String::from("gamedataconfigs")],
      }]
    );
  }

  #[test]
  fn a_copy_a_patch_replaced_outside_gamedata_counts_against_its_own_volume() {
    let source: XrayArchiveSource = source_mounted_at(
      &[BASE, PATCH],
      &["levels\\", "levels\\"],
      &[(BASE, "l01\\level", 10), (PATCH, "l01\\level", 20)],
      &ArchiveDataRoot::default(),
    );

    assert_eq!(source.count_entries(), 0);
    assert!(source.list_shadowed().is_empty(), "nothing reachable was replaced");

    let volumes: Vec<(&Path, usize)> = source
      .list_outside()
      .iter()
      .map(|outside| (outside.volume.as_path(), outside.count))
      .collect();

    assert_eq!(volumes, vec![(Path::new(BASE), 1), (Path::new(PATCH), 1)]);
  }

  #[test]
  fn a_declared_data_root_moves_what_is_reachable() {
    let fsgame: FsgameFile = FsgameFile::parse(
      "/game",
      "$fs_root$ = false| false|\n$game_data$ = false| true| $fs_root$| data\\\n",
    )
    .expect("fsgame parses");
    let source: XrayArchiveSource = source_mounted_at(
      &[BASE, PATCH],
      &["data\\", "gamedata\\"],
      &[(BASE, "configs\\data.ltx", 10), (PATCH, "configs\\gamedata.ltx", 20)],
      &fsgame.find_data_root(),
    );

    assert_eq!(source.get_size("configs\\data.ltx"), Some(10));
    assert_eq!(source.get_size("configs\\gamedata.ltx"), None);
    assert_eq!(source.list_outside().len(), 1);
    assert_eq!(source.list_outside()[0].volume, Path::new(PATCH));
  }

  #[test]
  fn a_directory_row_never_collides_with_the_directory_it_names() {
    // Directory rows are not entries. Counting one would both inflate the listing and report a collision against the
    // trailing-separator form of a name that is already indexed.
    let source: XrayArchiveSource = source(
      &[BASE],
      &[
        (BASE, "Textures\\", 0),
        (BASE, "textures", 10),
        (BASE, "textures\\a.dds", 20),
      ],
    );

    assert!(source.get_collisions().is_empty());
    assert_eq!(source.get_size("textures"), Some(10));
  }
}
