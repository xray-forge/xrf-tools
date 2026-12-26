use std::path::{Component, Components, Path, PathBuf};
use std::sync::Arc;

use xrf_chunk::FormatWidth;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::archive_read_policy::ArchiveReadPolicy;
use crate::archive_read_result::ArchiveReadResult;
use crate::archive_volume_discovery::ArchiveVolumeDiscovery;
use crate::payload::{ArchiveOpenVolumes, ArchiveSharedPayload};
use crate::volume::{
  ArchiveBlockTable, ArchiveDescriptor, ArchiveEntryNaming, ArchiveFileDescriptor, ArchiveReader,
  ArchiveVolumeContents, ArchiveVolumeFormat,
};

/// Volume set merged into a single name table.
///
/// Entries merge by their registered path, so the same authored name under two entry points stays two entries
/// ([`ArchiveDescriptor::join_entry_name`]). Every row of every volume is stored once and addressed by its position in
/// [`Self::list_entries`].
#[derive(Debug)]
pub struct ArchiveProject {
  /// Volumes in merge order; a later one wins.
  archives: Vec<ArchiveDescriptor>,
  /// Block table of each volume, at the volume's position in `archives`.
  blocks: Vec<ArchiveBlockTable>,
  /// Every row of every volume, by volume and then by row, so a later position always outranks an earlier one
  /// ([`ArchiveFileDescriptor::get_precedence`]).
  entries: Vec<ArchiveFileDescriptor>,
  /// Position in `entries` of the winning row of each project name. The key shares its allocation with the row's
  /// `name`.
  names: HashMap<Arc<str>, u32>,
  /// Whether the row at each position of `entries` wins its name, so winning rows can be listed in merge order.
  answers: Vec<bool>,
  /// Positions in `entries` of the file rows displaced by a later row, in displacement order.
  shadowed: Vec<u32>,
  /// Path of the only volume, or the common parent directory of all of them.
  root: PathBuf,
  /// Unpacked bytes of the winning rows.
  size_real: u64,
}

impl ArchiveProject {
  /// Opens one archive file, or every archive volume below a directory, recursively.
  ///
  /// # Errors
  ///
  /// Returns an error when the path cannot be walked, holds no volume or volumes of both formats, or a volume cannot be
  /// read.
  pub fn new(path: impl AsRef<Path>) -> XrfResult<Self> {
    Self::read_to_depth(path.as_ref(), usize::MAX)
  }

  /// Opens one archive file, or the archive volumes directly in a directory.
  ///
  /// # Errors
  ///
  /// Returns an error when the path cannot be walked, holds no volume or volumes of both formats, or a volume cannot be
  /// read.
  pub fn new_shallow(path: impl AsRef<Path>) -> XrfResult<Self> {
    Self::read_to_depth(path.as_ref(), 1)
  }

  /// Merges volumes already in memory, in the order given, as reading them from `root` would.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the set mixes both formats ([`ArchiveVolumeFormat::ensure_single`]), or holds more
  /// volumes or rows than a `u32` position addresses.
  pub fn from_volumes(volumes: Vec<ArchiveVolumeContents>, root: PathBuf) -> XrfResult<Self> {
    ArchiveVolumeFormat::ensure_single(volumes.iter().map(|volume| volume.descriptor.path.as_path()))?;

    // Reserves every row at once, so growing never moves the rows already held.
    let rows: usize = volumes.iter().map(|volume| volume.entries.len()).sum();
    let mut project: Self = Self {
      archives: Vec::with_capacity(volumes.len()),
      blocks: Vec::with_capacity(volumes.len()),
      entries: Vec::with_capacity(rows),
      names: HashMap::with_capacity(rows),
      answers: Vec::with_capacity(rows),
      shadowed: Vec::new(),
      root,
      size_real: 0,
    };

    for volume in volumes {
      project.merge_volume(volume)?;
    }

    Ok(project.summed())
  }

  fn read_to_depth(path: &Path, depth: usize) -> XrfResult<Self> {
    let is_single_volume: bool = path.is_file();

    if !is_single_volume {
      log::debug!("Reading archive directory: {}", format_path(path));
    }

    let volumes: Vec<PathBuf> = ArchiveVolumeDiscovery::discover(path, depth)?;

    if volumes.is_empty() {
      return Err(XrfError::invalid(format!(
        "Unable to read archives at location {}",
        format_path(path)
      )));
    }

    // Checked before any volume is read, so a mixed set is reported as such and not as a broken volume.
    ArchiveVolumeFormat::ensure_single(volumes.iter().map(PathBuf::as_path))?;

    // A named volume is its own root: mounting its parent instead would also mount sibling volumes that can shadow its
    // names.
    let root: PathBuf = if is_single_volume {
      path.to_path_buf()
    } else {
      Self::root_from_volumes(&volumes)
    };
    let contents: Vec<ArchiveVolumeContents> = volumes
      .iter()
      .map(|volume| {
        log::debug!("Reading archive file: {}", format_path(volume));

        ArchiveReader::from_path(volume)?.read_archive()
      })
      .collect::<XrfResult<_>>()?;

    Self::from_volumes(contents, root)
  }

  /// Appends the rows of one volume and merges them into the name table.
  fn merge_volume(&mut self, contents: ArchiveVolumeContents) -> XrfResult {
    let ArchiveVolumeContents {
      descriptor: archive,
      entries,
      blocks,
    } = contents;

    // A descriptor addresses volumes and rows by `u32`, so a larger set is refused instead of misattributing entries.
    let volume: u32 = u32::narrow(self.archives.len(), "archive volume count")?;
    let first: u32 = u32::narrow(self.entries.len(), "archive row count")?;

    u32::narrow(self.entries.len() + entries.len(), "archive row count")?;

    let naming: ArchiveEntryNaming = ArchiveEntryNaming::of(&archive);

    // A later row replaces an earlier one of the same name, across volumes and within one, as `CLocatorAPI::Register`
    // overwrites it. The displaced row is kept as a shadowed copy.
    for (row, entry) in (0u32..).zip(entries) {
      // In range: a set of more than `u32::MAX` rows was refused above.
      let position: u32 = first + row;
      let entry: ArchiveFileDescriptor = entry.in_volume(volume).at_row(row).named_by(&naming);

      // Directory rows are not kept: every volume records the directories it contains, so a displaced one hides
      // nothing.
      if let Some(displaced) = self.names.insert(Arc::clone(&entry.name), position) {
        self.answers[displaced as usize] = false;

        if !self.entries[displaced as usize].is_directory {
          self.shadowed.push(displaced);
        }
      }

      self.entries.push(entry);
      self.answers.push(true);
    }

    self.archives.push(archive);
    self.blocks.push(blocks);

    Ok(())
  }

  /// Returns the project with its unpacked size summed over the winning rows.
  fn summed(mut self) -> Self {
    self.size_real = self.list_files().map(|file| file.size_real).sum();
    self
  }

  /// Lists the volumes [`Self::new`] would read at a path, in merge order.
  ///
  /// # Errors
  ///
  /// Returns an error when anything below the path cannot be walked.
  pub fn discover_volumes(path: impl AsRef<Path>) -> XrfResult<Vec<PathBuf>> {
    ArchiveVolumeDiscovery::discover(path.as_ref(), usize::MAX)
  }

  /// Returns the volume holding an entry's payload.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the entry names a volume outside this project.
  pub fn get_volume_of(&self, descriptor: &ArchiveFileDescriptor) -> XrfResult<&ArchiveDescriptor> {
    self.archives.get(descriptor.volume as usize).ok_or_else(|| {
      XrfError::invalid(format!(
        "entry '{}' names volume {}, and its project holds {}",
        descriptor.name,
        descriptor.volume,
        self.archives.len()
      ))
    })
  }

  /// Returns the block table of the volume at position `volume` of [`Self::list_archives`].
  pub(crate) fn get_blocks(&self, volume: usize) -> &ArchiveBlockTable {
    &self.blocks[volume]
  }

  /// Lists the volumes in merge order, where [`ArchiveFileDescriptor::volume`] is a position.
  ///
  /// A later volume wins, so a caller searching the volumes one by one must go in reverse to find the winning copy.
  pub fn list_archives(&self) -> &[ArchiveDescriptor] {
    &self.archives
  }

  /// Returns the path of the only volume when one file was read, or the common parent directory of the volumes.
  pub fn get_root(&self) -> &Path {
    &self.root
  }

  /// Returns the unpacked bytes of the merged entries.
  pub fn get_real_size(&self) -> u64 {
    self.size_real
  }

  /// Sums the stored bytes of the merged entries.
  pub fn sum_compressed_size(&self) -> u64 {
    self.list_files().map(|file| file.size_compressed).sum()
  }

  /// Lists every row of every volume in merge order, by volume and then by row, displaced copies and directories
  /// included. The index of a row is its position for [`Self::get_entry`].
  pub fn list_entries(&self) -> &[ArchiveFileDescriptor] {
    &self.entries
  }

  /// Returns the row at `position` of [`Self::list_entries`], or `None` past the end.
  pub fn get_entry(&self, position: u32) -> Option<&ArchiveFileDescriptor> {
    self.entries.get(position as usize)
  }

  /// Finds the winning row of an exact project name.
  pub fn find_file(&self, name: &str) -> Option<&ArchiveFileDescriptor> {
    self.names.get(name).map(|position| &self.entries[*position as usize])
  }

  /// Lists the winning rows in merge order, one per name, directories included.
  pub fn list_files(&self) -> impl Iterator<Item = &ArchiveFileDescriptor> {
    self
      .entries
      .iter()
      .zip(&self.answers)
      .filter_map(|(entry, answers)| answers.then_some(entry))
  }

  /// Lists the file rows displaced by a later row, in displacement order. Displaced directories are left out.
  pub fn list_shadowed(&self) -> impl ExactSizeIterator<Item = &ArchiveFileDescriptor> {
    self.shadowed.iter().map(|position| &self.entries[*position as usize])
  }

  /// Counts the merged names, files and directories alike.
  pub fn count_names(&self) -> usize {
    self.names.len()
  }

  /// Counts the merged files, without directories.
  pub fn count_files(&self) -> usize {
    self.list_files().filter(|entry| !entry.is_directory).count()
  }

  /// Counts the merged directory rows.
  pub fn count_directories(&self) -> usize {
    self.names.len() - self.count_files()
  }

  /// Returns the deepest directory above every volume.
  fn root_from_volumes(volumes: &[PathBuf]) -> PathBuf {
    let Some((first, rest)) = volumes.split_first() else {
      return PathBuf::new();
    };
    let mut common: Vec<Component<'_>> = Self::parent_components(first).collect();

    for volume in rest {
      let common_length: usize = common
        .iter()
        .zip(Self::parent_components(volume))
        .take_while(|(left, right)| **left == *right)
        .count();

      common.truncate(common_length);
    }

    common.into_iter().collect()
  }

  fn parent_components(volume: &Path) -> Components<'_> {
    volume.parent().unwrap_or_else(|| Path::new("")).components()
  }

  /// Opens every volume of the set, one handle each, until the returned value is dropped.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a volume cannot be opened or its length cannot be read.
  pub fn open_volumes(&self) -> XrfResult<ArchiveOpenVolumes<'_>> {
    ArchiveOpenVolumes::open(self)
  }

  /// Opens only the volume holding an entry, to read that volume's entries.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the entry names a volume outside this project, and an IO error when its volume
  /// cannot be opened or its length cannot be read.
  pub fn open_volume_of(&self, descriptor: &ArchiveFileDescriptor) -> XrfResult<ArchiveOpenVolumes<'_>> {
    ArchiveOpenVolumes::open_one(self, descriptor)
  }

  /// Reads the unpacked contents of an archived file into memory.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when no merged entry has this name, and an error when its volume cannot be opened or its
  /// payload cannot be read or verified.
  pub fn read_file_bytes(&self, name: &str) -> XrfResult<Vec<u8>> {
    let descriptor: &ArchiveFileDescriptor = self.get_file(name)?;

    self.open_volume_of(descriptor)?.read_bytes(descriptor)
  }

  /// Reads an archived file as Windows-1251 text, if `policy` allows it.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry is missing, the policy refuses it, or its bytes cannot be read or decoded.
  pub fn read_file_as_string(&self, name: &str, policy: &ArchiveReadPolicy) -> XrfResult<ArchiveReadResult> {
    log::info!("Trying to read file from archive: {name}");

    let descriptor: &ArchiveFileDescriptor = self.get_file(name)?;

    policy.ensure_can_read_as_text(name, descriptor.size_real)?;

    ArchiveReadResult::decode(
      name,
      &self.open_volume_of(descriptor)?.read_bytes(descriptor)?,
      descriptor.size_real,
    )
  }

  fn get_file(&self, name: &str) -> XrfResult<&ArchiveFileDescriptor> {
    self
      .find_file(name)
      .ok_or_else(|| XrfError::not_found(format!("Cannot read '{name}' - no such file in the archive.")))
  }

  /// Lists the payloads shared by several merged files, in volume and offset order.
  pub fn list_shared_payloads(&self) -> Vec<ArchiveSharedPayload> {
    ArchiveSharedPayload::derive(self.list_files())
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};
  use std::sync::Arc;

  use xrf_chunk::XrayWrite;
  use xrf_testing::GeneratedResources;

  use super::ArchiveProject;
  use crate::volume::{
    ArchiveBlockTable, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveVolumeContents, ArchiveVolumeFormat,
  };

  #[test]
  fn a_name_one_volume_records_twice_keeps_the_later_row_and_shadows_the_earlier() {
    // `CLocatorAPI::Register` overwrites a name it already holds within one volume too, so the earlier row is shadowed.
    let mut descriptors: Vec<u8> = Vec::new();

    for crc in [1u32, 2] {
      let name: &[u8] = b"configs\\system.ltx";

      descriptors.write_u16(16 + name.len() as u16).expect("header size");
      descriptors.write_u32(0).expect("size real");
      descriptors.write_u32(0).expect("size compressed");
      descriptors.write_u32(crc).expect("crc");
      descriptors.extend_from_slice(name);
      descriptors.write_u32(0).expect("offset");
    }

    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(1).expect("chunk id");
    bytes.write_u32(descriptors.len() as u32).expect("chunk size");
    bytes.extend_from_slice(&descriptors);

    let root: PathBuf = GeneratedResources::create_dir("archive_project/repeated_name").expect("scratch root");
    let path: PathBuf = root.join("configs.db0");

    xrf_fs::write(&path, bytes).expect("volume written");

    let project: ArchiveProject = ArchiveProject::new(&path).expect("the volume opens");

    assert_eq!(
      project.find_file("configs\\system.ltx").expect("named").crc,
      2,
      "the later row answers"
    );
    assert_eq!(
      project.list_shadowed().map(|entry| entry.crc).collect::<Vec<u32>>(),
      [1],
      "the earlier row is kept as shadowed"
    );
  }

  #[test]
  fn volumes_in_memory_merge_as_read_ones_do() {
    let volume = |path: &str, mount_prefix: &str, names: &[&str]| ArchiveVolumeContents {
      descriptor: ArchiveDescriptor {
        created_at: None,
        entries: names.len(),
        format: ArchiveVolumeFormat::Db,
        modified_at: None,
        output_root_path: PathBuf::new(),
        mount_prefix: String::from(mount_prefix),
        path: PathBuf::from(path),
        size_compressed: 0,
        size_real: 0,
      },
      entries: names
        .iter()
        .map(|name| ArchiveFileDescriptor::new(0, Arc::from(*name), 0, 1, 1))
        .collect(),
      blocks: ArchiveBlockTable::default(),
    };
    let project: ArchiveProject = ArchiveProject::from_volumes(
      vec![
        volume("base.db0", "gamedata\\", &["configs\\", "configs\\system.ltx"]),
        volume("patch.db1", "gamedata\\configs\\", &["system.ltx", "game.ltx"]),
      ],
      PathBuf::from("db"),
    )
    .expect("the set merges");

    // Every row is kept once in merge order, with its volume, row and project name.
    let rows: Vec<(u32, u32, &str)> = project
      .list_entries()
      .iter()
      .map(|entry| (entry.volume, entry.row, &*entry.name))
      .collect();

    assert_eq!(
      rows,
      [
        (0, 0, "configs\\"),
        (0, 1, "configs\\system.ltx"),
        (1, 0, "configs\\system.ltx"),
        (1, 1, "configs\\game.ltx")
      ]
    );
    assert_eq!(
      project.find_file("configs\\system.ltx").map(|entry| entry.volume),
      Some(1)
    );
    assert_eq!(
      project.list_shadowed().map(|entry| entry.volume).collect::<Vec<u32>>(),
      [0],
      "the base copy the patch displaced"
    );
    assert_eq!(project.count_names(), 3);
    assert_eq!(
      project.get_real_size(),
      3,
      "summed over the three names of the merged table"
    );
  }

  fn write_stored_volume(path: &Path, name: &str, payload: &[u8]) {
    let mut bytes: Vec<u8> = Vec::new();

    bytes.write_u32(0).expect("data chunk id");
    bytes.write_u32(payload.len() as u32).expect("data chunk size");
    bytes.extend_from_slice(payload);

    let mut descriptors: Vec<u8> = Vec::new();

    descriptors.write_u16(16 + name.len() as u16).expect("header size");
    descriptors.write_u32(payload.len() as u32).expect("size real");
    descriptors.write_u32(payload.len() as u32).expect("size compressed");
    descriptors
      .write_u32(ArchiveFileDescriptor::crc_of(payload))
      .expect("crc");
    descriptors.extend_from_slice(name.as_bytes());
    descriptors.write_u32(8).expect("offset");

    bytes.write_u32(1).expect("table chunk id");
    bytes.write_u32(descriptors.len() as u32).expect("table chunk size");
    bytes.extend_from_slice(&descriptors);

    xrf_fs::write(path, bytes).expect("volume written");
  }

  #[test]
  fn reading_one_entry_opens_only_its_own_volume() {
    let root: PathBuf = GeneratedResources::create_dir("archive_project/one_volume").expect("scratch root");

    write_stored_volume(&root.join("base.db0"), "configs\\a.ltx", b"[a]");
    write_stored_volume(&root.join("base.db1"), "configs\\b.ltx", b"[b]");

    let project: ArchiveProject = ArchiveProject::new(&root).expect("the set opens");

    xrf_fs::remove_file(root.join("base.db0")).expect("the other volume is removed");

    assert_eq!(
      project.read_file_bytes("configs\\b.ltx").expect("its own volume opens"),
      b"[b]"
    );
    assert!(project.read_file_bytes("configs\\a.ltx").is_err(), "its volume is gone");
    assert!(
      project.open_volumes().is_err(),
      "every volume is opened for a run over the set"
    );

    let descriptor: &ArchiveFileDescriptor = project.find_file("configs\\b.ltx").expect("named");
    let other: &ArchiveFileDescriptor = project.find_file("configs\\a.ltx").expect("named");

    assert!(
      project
        .open_volume_of(descriptor)
        .expect("its own volume opens")
        .read_bytes(other)
        .is_err(),
      "an entry of a volume left closed is refused, not read from another"
    );
  }

  #[test]
  fn project_root_is_the_common_parent_of_all_archives() {
    let volumes: [PathBuf; 2] = [
      PathBuf::from("/game/database/configs.db0"),
      PathBuf::from("/game/database/patches/patch.db"),
    ];

    assert_eq!(ArchiveProject::root_from_volumes(&volumes), Path::new("/game/database"));
  }
}
