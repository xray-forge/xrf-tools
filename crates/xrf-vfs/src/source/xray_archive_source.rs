use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;
use std::fmt::{Debug, Formatter};
use std::ops::Bound;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_archive::{ArchiveDataRoot, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveProject};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::asset::{XrayAsset, XrayAssetContainer};
use crate::path::{XrayCollisionSite, XrayLogicalPath, XrayPathCollision, is_component_prefix};
use crate::search::{XrayShadowedCopy, XrayShadowingEntry};
use crate::source::{XrayAssetSource, XrayOutsideEntries, XraySourceKind, label_from_path};

/// Mounts an archive volume set as a read-only asset source.
pub struct XrayArchiveSource {
  label: String,
  project: ArchiveProject,
  /// Normalized logical path to the key `project.files` stores.
  entries: BTreeMap<String, IndexedEntry>,
  collisions: Vec<XrayPathCollision>,
  /// Copies a later volume overrode, in engine-path order.
  shadowed: Vec<XrayShadowedCopy>,
  /// Files registered outside the gamedata directory, per volume in merge order.
  outside: Vec<XrayOutsideEntries>,
}

/// What one fold of a volume set onto engine identities produced.
struct XrayArchiveIndex {
  /// The copy each engine identity resolves to.
  entries: BTreeMap<String, IndexedEntry>,
  /// Copies no lookup reaches, because another entry of the same volume claims their identity.
  collisions: Vec<XrayPathCollision>,
  /// Copies a higher-ranked volume overrode, in engine-path order.
  shadowed: Vec<XrayShadowedCopy>,
  /// Files registered outside the gamedata directory, per volume in merge order.
  outside: Vec<XrayOutsideEntries>,
}

/// Key an index uses for archived files.
enum IndexKey<'a> {
  /// Logical path under one installation's gamedata; files registered elsewhere have none.
  Logical(&'a ArchiveDataRoot),
  /// Project name, which every file has.
  Name,
}

/// Place of an archived file relative to the gamedata directory.
enum EntryPlace {
  /// Inside it, at this engine identity.
  Logical(String),
  /// Outside it, at this normalized path relative to `$fs_root$`.
  Outside(String),
  /// Nowhere, since the authored name is not a valid X-Ray path.
  Unnamed,
}

/// What one engine identity resolves to inside a volume set.
struct IndexedEntry {
  /// The archive's own name for the entry, shared with the descriptor that owns it rather than cloned.
  name: Arc<str>,
  /// Volume holding it, as a position in [`ArchiveProject::archives`].
  volume: u32,
}

impl IndexedEntry {
  fn of(descriptor: &ArchiveFileDescriptor, name: &Arc<str>) -> Self {
    Self {
      name: Arc::clone(name),
      volume: descriptor.volume,
    }
  }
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
    let index: XrayArchiveIndex = Self::index(project, &IndexKey::Name);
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
            .and_then(|entry| project.files.get(&entry.name))
          else {
            continue;
          };

          let asset: XrayAsset = XrayAsset::new(
            XrayLogicalPath::from_normalized(logical_path.to_string()),
            Self::resolve_volume_container(project, winner.volume),
          );
          let mut entry: XrayShadowingEntry = XrayShadowingEntry::new(asset, u64::from(winner.size_real));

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
    } = Self::index(&project, &IndexKey::Logical(data_root));

    Self {
      label,
      project,
      entries,
      collisions,
      shadowed,
      outside,
    }
  }

  /// Folds authored names to engine identities, ranking every copy of one identity and classifying what lost.
  fn index(project: &ArchiveProject, key: &IndexKey<'_>) -> XrayArchiveIndex {
    let mut entries: BTreeMap<String, IndexedEntry> = BTreeMap::new();
    // Losers only, so an uncontested identity - which is nearly all of them - allocates nothing here at all.
    let mut losers: Vec<(String, &ArchiveFileDescriptor)> = Vec::new();
    // Keyed by volume so the report reads in merge order; empty for nearly every set.
    let mut outside: BTreeMap<u32, XrayOutsideEntries> = BTreeMap::new();
    let mut place = |descriptor: &ArchiveFileDescriptor| match Self::find_place(project, key, descriptor) {
      EntryPlace::Logical(identity) => Some(identity),
      EntryPlace::Outside(registered) => {
        let volume: &mut XrayOutsideEntries = outside.entry(descriptor.volume).or_insert_with(|| XrayOutsideEntries {
          volume: Self::resolve_volume_path(project, descriptor.volume),
          count: 0,
          directories: Vec::new(),
        });
        let first: &str = registered.split('\\').next().unwrap_or(&registered);

        volume.count += 1;

        if !volume.directories.iter().any(|directory| directory == first) {
          volume.directories.push(first.to_string());
        }

        None
      }
      EntryPlace::Unnamed => None,
    };

    for (name, descriptor) in &project.files {
      if descriptor.is_directory {
        continue;
      }

      let Some(normalized) = place(descriptor) else {
        continue;
      };

      match entries.entry(normalized) {
        Entry::Vacant(slot) => {
          slot.insert(IndexedEntry::of(descriptor, name));
        }
        Entry::Occupied(mut slot) => {
          let incumbent: &ArchiveFileDescriptor = project
            .files
            .get(&slot.get().name)
            .expect("an indexed name belongs to the table it was read from");

          if descriptor.get_precedence() > incumbent.get_precedence() {
            losers.push((slot.key().clone(), incumbent));
            slot.insert(IndexedEntry::of(descriptor, name));
          } else {
            losers.push((slot.key().clone(), descriptor));
          }
        }
      }
    }

    // What the name-table merge overwrote. Each is outranked by the entry that displaced it - same name within the
    // project, so same mount, later volume - so one can never win its identity, and every one of them is a loser
    // without being compared.
    for descriptor in &project.shadowed {
      if descriptor.is_directory {
        continue;
      }

      if let Some(normalized) = place(descriptor) {
        losers.push((normalized, descriptor));
      }
    }

    let (collisions, shadowed) = Self::classify(project, &entries, losers);
    let outside: Vec<XrayOutsideEntries> = outside
      .into_values()
      .map(|mut volume| {
        volume.directories.sort();
        volume
      })
      .collect();

    XrayArchiveIndex {
      entries,
      collisions,
      shadowed,
      outside,
    }
  }

  /// Sorts each contested identity into the copies a patch buried and the copies nothing can reach.
  fn classify(
    project: &ArchiveProject,
    entries: &BTreeMap<String, IndexedEntry>,
    losers: Vec<(String, &ArchiveFileDescriptor)>,
  ) -> (Vec<XrayPathCollision>, Vec<XrayShadowedCopy>) {
    let mut collisions: Vec<XrayPathCollision> = Vec::new();
    let mut shadowed: Vec<XrayShadowedCopy> = Vec::new();
    let mut contested: HashMap<String, Vec<&ArchiveFileDescriptor>> = HashMap::new();

    for (logical_path, descriptor) in losers {
      contested.entry(logical_path).or_default().push(descriptor);
    }

    for (logical_path, mut behind) in contested {
      let Some(winner) = entries
        .get(&logical_path)
        .and_then(|entry| project.files.get(&entry.name))
      else {
        continue;
      };

      // Highest precedence first, so each copy is judged against the one directly ahead of it. The winner outranks
      // every one of them by construction, so it leads without being sorted in.
      behind.sort_by_key(|descriptor| Reverse(descriptor.get_precedence()));

      for (index, loser) in behind.iter().enumerate() {
        let ahead: &ArchiveFileDescriptor = if index == 0 { winner } else { behind[index - 1] };

        if ahead.volume == loser.volume {
          collisions.push(XrayPathCollision {
            kept: Self::resolve_site(project, ahead),
            logical_path: XrayLogicalPath::from_normalized(logical_path.clone()),
            unreachable: Self::resolve_site(project, loser),
          });
        } else {
          let asset: XrayAsset = XrayAsset::new(
            XrayLogicalPath::from_normalized(logical_path.clone()),
            Self::resolve_volume_container(project, loser.volume),
          );

          shadowed.push(XrayShadowedCopy::new(asset, u64::from(loser.size_real)));
        }
      }
    }

    // Sorted, so a report reads the same twice: the groups above come out of a `HashMap` in no order at all.
    collisions.sort_by(|first, second| first.logical_path.as_str().cmp(second.logical_path.as_str()));
    shadowed.sort_by(|first, second| first.asset.get_logical_path().cmp(second.asset.get_logical_path()));

    (collisions, shadowed)
  }

  /// Returns where the engine registers an entry, keyed as `key` asks.
  fn find_place(project: &ArchiveProject, key: &IndexKey<'_>, descriptor: &ArchiveFileDescriptor) -> EntryPlace {
    match key {
      IndexKey::Name => match XrayLogicalPath::normalize(&descriptor.name) {
        Ok(name) => EntryPlace::Logical(name),
        Err(error) => Self::skip(descriptor, &error),
      },
      IndexKey::Logical(data_root) => {
        let volume: &ArchiveDescriptor = match project.get_volume_of(descriptor) {
          Ok(volume) => volume,
          Err(error) => return Self::skip(descriptor, &error),
        };

        // Nearly every volume mounts at gamedata itself, whose entries' logical paths are their authored names, unless
        // a name is one no lookup spells.
        let identity: XrfResult<String> =
          if data_root.is_mounted_at(&volume.mount_prefix) && ArchiveDataRoot::is_spelled(&descriptor.authored_name) {
            XrayLogicalPath::normalize(&descriptor.authored_name)
          } else {
            let registered: String = volume.join_registered_path(&descriptor.authored_name);

            match data_root.find_below(&registered) {
              Some(below) if !below.is_empty() => XrayLogicalPath::normalize(below),
              // Registered at the gamedata directory itself, or where no lookup spells at all, as a doubled separator
              // does: not outside gamedata, nowhere.
              Some(_) => {
                return Self::skip(
                  descriptor,
                  &XrfError::invalid(format!("it registers at the gamedata directory '{registered}' itself")),
                );
              }
              None if !ArchiveDataRoot::is_spelled(&registered) => {
                return Self::skip(
                  descriptor,
                  &XrfError::invalid(format!("it registers at '{registered}', which no lookup spells")),
                );
              }
              None => {
                return match XrayLogicalPath::normalize(&registered) {
                  Ok(registered) => EntryPlace::Outside(registered),
                  Err(error) => Self::skip(descriptor, &error),
                };
              }
            }
          };

        match identity {
          Ok(identity) => EntryPlace::Logical(identity),
          Err(error) => Self::skip(descriptor, &error),
        }
      }
    }
  }

  /// Logs and returns a skipped entry that no path can name.
  fn skip(descriptor: &ArchiveFileDescriptor, error: &XrfError) -> EntryPlace {
    log::warn!("Skipping archive entry '{}': {error}", descriptor.name);

    EntryPlace::Unnamed
  }

  /// The volume one copy sits in, which is what a person needs to act on it.
  fn resolve_volume_container(project: &ArchiveProject, volume: u32) -> XrayAssetContainer {
    XrayAssetContainer::Archive {
      path: Self::resolve_volume_path(project, volume),
    }
  }

  /// Returns the file of volume `volume`, or the set's root when there is none.
  fn resolve_volume_path(project: &ArchiveProject, volume: u32) -> PathBuf {
    project
      .archives
      .get(volume as usize)
      .map_or_else(|| project.root.clone(), |volume| volume.path.clone())
  }

  /// Where an authored entry sits, for a collision diagnostic.
  fn resolve_site(project: &ArchiveProject, descriptor: &ArchiveFileDescriptor) -> XrayCollisionSite {
    XrayCollisionSite::Archived {
      name: descriptor.name.to_string(),
      volume: project
        .archives
        .get(descriptor.volume as usize)
        .map(|volume| volume.path.clone())
        .unwrap_or_default(),
    }
  }

  /// The merged volume set behind this source, for consumers that need descriptor-level detail.
  pub fn get_project(&self) -> &ArchiveProject {
    &self.project
  }
}

/// Written by hand rather than derived, because a derived one would print the whole name table - 17,188 assets for
/// Anomaly's texture volumes alone. What identifies a mount is which volume set it is and how much it holds.
impl Debug for XrayArchiveSource {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("XrayArchiveSource")
      .field("label", &self.label)
      .field("root", &self.project.root)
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
    &self.project.root
  }

  fn contains(&self, path: &str) -> bool {
    self.entries.contains_key(path)
  }

  /// Names the volume the entry sits in, not the set's root: a directory-mounted set answers for many volumes, and a
  /// caller comparing two copies of one path needs to see which files they are.
  fn locate(&self, path: &str) -> Option<XrayAssetContainer> {
    self
      .entries
      .get(path)
      .map(|entry| Self::resolve_volume_container(&self.project, entry.volume))
  }

  fn read(&self, path: &str) -> XrfResult<Vec<u8>> {
    let Some(entry) = self.entries.get(path) else {
      // Absent, not unreadable: the distinction lets a caller fall back rather than fail.
      return Err(XrfError::not_found(format!(
        "no archive entry '{path}' in {}",
        self.label
      )));
    };

    self.project.read_file_bytes(&entry.name)
  }

  /// Answers from the volume's name table, so no entry is decompressed to learn its size.
  fn get_size(&self, path: &str) -> Option<u64> {
    self
      .entries
      .get(path)
      .and_then(|entry| self.project.files.get(&entry.name))
      .map(|descriptor| u64::from(descriptor.size_real))
  }

  /// Answers from the keyed name table, which already folded away directory records and unreachable duplicates.
  fn count_entries(&self) -> usize {
    self.entries.len()
  }

  /// The set's volumes as [`ArchiveProject`] merged them, so the last one is the one that won a shared name.
  fn list_volumes(&self) -> &[ArchiveDescriptor] {
    &self.project.archives
  }

  /// Answers from the volume's name table, which is where the packer recorded it and where the engine reads it back.
  fn get_recorded_crc(&self, path: &str) -> Option<u32> {
    self
      .entries
      .get(path)
      .and_then(|entry| self.project.files.get(&entry.name))
      .map(|descriptor| descriptor.crc)
  }

  fn list_entries<'a>(&'a self, prefix: Option<&'a str>) -> Box<dyn Iterator<Item = String> + 'a> {
    let Some(prefix) = prefix else {
      return Box::new(self.entries.keys().cloned());
    };

    // Ordered keys put everything under a prefix in one run starting at it, so a listing reads its own subtree
    // instead of every entry the volume set holds.
    Box::new(
      self
        .entries
        .range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
        .map(|(path, _)| path)
        .take_while(move |path| path.starts_with(prefix))
        .filter(move |path| is_component_prefix(path, prefix))
        .cloned(),
    )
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

  use xrf_archive::{ArchiveDataRoot, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveProject};
  use xrf_collections::HashMap;

  use super::XrayArchiveSource;
  use crate::asset::XrayAssetContainer;
  use crate::mount::FsgameFile;
  use crate::path::{XrayCollisionSite, XrayLogicalPath, XrayPathCollision};
  use crate::search::XrayShadowedCopy;
  use crate::source::{XrayAssetSource, XrayOutsideEntries};

  const BASE: &str = "C:\\game\\db\\base.db0";
  const PATCH: &str = "C:\\game\\db\\patch.db1";

  /// A merged name table, as [`ArchiveProject`] hands one over: volumes in merge order, entries keyed as authored.
  fn project(volumes: &[&str], files: &[(&str, &str, u32)]) -> ArchiveProject {
    let merged: (HashMap<Arc<str>, ArchiveFileDescriptor>, Vec<ArchiveFileDescriptor>) = merge(volumes, files);

    ArchiveProject {
      archives: volumes
        .iter()
        .map(|volume| ArchiveDescriptor {
          created_at: None,
          entries: 0,
          modified_at: None,
          output_root_path: PathBuf::from("gamedata"),
          mount_prefix: String::from("gamedata\\"),
          path: PathBuf::from(*volume),
          size_compressed: 0,
          size_real: 0,
        })
        .collect(),
      files: merged.0,
      root: PathBuf::from("C:\\game\\db"),
      shadowed: merged.1,
      size_real: 0,
    }
  }

  /// Merges the cases into a name table the way [`ArchiveProject`] does: volume by volume, keeping what is displaced.
  fn merge(
    volumes: &[&str],
    files: &[(&str, &str, u32)],
  ) -> (HashMap<Arc<str>, ArchiveFileDescriptor>, Vec<ArchiveFileDescriptor>) {
    let mut table: HashMap<Arc<str>, ArchiveFileDescriptor> = HashMap::new();
    let mut displaced: Vec<ArchiveFileDescriptor> = Vec::new();

    // Cases name their volume, which reads better than a position; the project addresses it by position, so the
    // fixture resolves one to the other exactly as reading a real set does.
    let mut ordered: Vec<(u32, &str, u32)> = files
      .iter()
      .map(|(volume, name, size)| {
        let index: u32 = volumes
          .iter()
          .position(|candidate| candidate == volume)
          .expect("an entry names a volume of its own set") as u32;

        (index, *name, *size)
      })
      .collect();

    // By volume, because a set is read in merge order however a case happens to list its entries. Stable, so a
    // volume's entries keep the order the case lists them in, which is the order of their rows.
    ordered.sort_by_key(|(index, _, _)| *index);

    let mut rows: Vec<u32> = vec![0; volumes.len()];

    for (index, name, size) in ordered {
      let name: Arc<str> = Arc::from(name);
      let row: &mut u32 = &mut rows[index as usize];
      let descriptor: ArchiveFileDescriptor = ArchiveFileDescriptor::new(0, Arc::clone(&name), 0, size, size)
        .in_volume(index)
        .at_row(*row);

      *row += 1;

      if let Some(previous) = table.insert(name, descriptor) {
        displaced.push(previous);
      }
    }

    (table, displaced)
  }

  fn source(volumes: &[&str], files: &[(&str, &str, u32)]) -> XrayArchiveSource {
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
    files: &[(&str, &str, u32)],
    data_root: &ArchiveDataRoot,
  ) -> XrayArchiveSource {
    let mut project: ArchiveProject = project(volumes, files);

    for (volume, mount_prefix) in project.archives.iter_mut().zip(mount_prefixes) {
      volume.mount_prefix = String::from(*mount_prefix);
    }

    XrayArchiveSource::from_project(project, String::from("db"), data_root)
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
        let mut project: ArchiveProject = project(&[BASE], &[]);

        project.archives[0].mount_prefix = String::from(prefix);

        let listed: String = project.archives[0].join_entry_name(authored).into_owned();
        let mut descriptor: ArchiveFileDescriptor = ArchiveFileDescriptor::new(0, authored.into(), 0, 1, 1);

        descriptor.name = listed.as_str().into();
        project.files.insert(Arc::clone(&descriptor.name), descriptor);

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
