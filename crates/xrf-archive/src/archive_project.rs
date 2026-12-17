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

/// One volume set at a caller-given path, merged into a single name table. Entries merge by their registered path, so
/// the same authored name under two entry points stays two entries ([`ArchiveDescriptor::join_entry_name`]).
///
/// Every row of every volume is held once and addressed by its position ([`Self::list_entries`]); the name table and
/// the displaced copies are positions into that store, so a consumer keying the set another way keeps positions too.
#[derive(Debug)]
pub struct ArchiveProject {
  /// Volumes in merge order: a later one wins the name table.
  archives: Vec<ArchiveDescriptor>,
  /// How each volume's LZ4 entries are cut into blocks, at the volume's position in `archives`.
  blocks: Vec<ArchiveBlockTable>,
  /// Every row of every volume, each held once, in merge order - by volume, then by row - so a later position always
  /// outranks an earlier one ([`ArchiveFileDescriptor::get_precedence`]).
  entries: Vec<ArchiveFileDescriptor>,
  /// Position in `entries` of the row each project name answers with, keyed by the same allocation that row carries as
  /// its `name`.
  names: HashMap<Arc<str>, u32>,
  /// Whether the row at each position of `entries` is the one its name answers with, so the name table can be walked
  /// in merge order, row after row, rather than in the hash table's order.
  answers: Vec<bool>,
  /// Positions in `entries` of the file rows a later row displaced in the merge, in the order they were displaced.
  shadowed: Vec<u32>,
  /// The tightest path holding exactly these volumes.
  root: PathBuf,
  /// Bytes the merged name table's entries occupy once unpacked, summed when the set was merged.
  size_real: u64,
}

impl ArchiveProject {
  /// Reads one archive file or all archive volumes recursively under a directory.
  ///
  /// # Errors
  ///
  /// Returns an error when the path cannot be walked, no archive volume is found, volumes of both formats are, or a
  /// volume cannot be read.
  pub fn new(path: impl AsRef<Path>) -> XrfResult<Self> {
    Self::read_to_depth(path.as_ref(), usize::MAX)
  }

  /// Reads one archive file or archive volumes directly under a directory.
  ///
  /// # Errors
  ///
  /// Returns an error when the path cannot be walked, no archive volume is found, volumes of both formats are, or a
  /// volume cannot be read.
  pub fn new_shallow(path: impl AsRef<Path>) -> XrfResult<Self> {
    Self::read_to_depth(path.as_ref(), 1)
  }

  /// Merges volumes already in memory, in the order given, exactly as reading them from `root` would: each row is
  /// attributed to its volume and position, named by its volume's entry point, and a later row takes a name an earlier
  /// one holds.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the set holds volumes of both formats ([`ArchiveVolumeFormat::ensure_single`]), or
  /// more volumes or rows than a `u32` position addresses.
  pub fn from_volumes(volumes: Vec<ArchiveVolumeContents>, root: PathBuf) -> XrfResult<Self> {
    ArchiveVolumeFormat::ensure_single(volumes.iter().map(|volume| volume.descriptor.path.as_path()))?;

    // Sized for every row of every volume at once, so the store never moves the rows it already holds while it grows.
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

    // Before any is read, so a mixed set is told as one rather than by what is wrong inside a volume of it.
    ArchiveVolumeFormat::ensure_single(volumes.iter().map(PathBuf::as_path))?;

    // A named volume is its own root. Its parent would be a wider path than the project, and mounting that to read an
    // entry back would answer out of whichever sibling volume shadows the name.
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

  /// Appends one volume's rows to the store and folds them into the name table.
  fn merge_volume(&mut self, contents: ArchiveVolumeContents) -> XrfResult {
    let ArchiveVolumeContents {
      descriptor: archive,
      entries,
      blocks,
    } = contents;

    // A set of more than `u32::MAX` volumes or rows cannot be addressed by a descriptor, and a silent narrowing here
    // would attribute entries to the wrong file or position rather than refusing the set.
    let volume: u32 = u32::narrow(self.archives.len(), "archive volume count")?;
    let first: u32 = u32::narrow(self.entries.len(), "archive row count")?;

    u32::narrow(self.entries.len() + entries.len(), "archive row count")?;

    let naming: ArchiveEntryNaming = ArchiveEntryNaming::of(&archive);

    // Volumes merge in order, so a later one overwrites an entry an earlier one registers at the same place. The
    // displaced entry is kept rather than dropped: it is the copy a patch volume replaced, and nothing downstream can
    // reconstruct it once the table has folded. Attributing each entry here is the only point that knows both the
    // entry and which volume of the set it arrived from.
    // Rows merge in the volume's order too, so a name one volume lists twice answers with its later row, as
    // `CLocatorAPI::Register` overwrites it, and the earlier row is shadowed like any other displaced copy.
    for (row, entry) in (0u32..).zip(entries) {
      // In range: the set's row count, this volume's included, was refused above if it passed `u32::MAX`.
      let position: u32 = first + row;
      let entry: ArchiveFileDescriptor = entry.in_volume(volume).at_row(row).named_by(&naming);

      // A displaced directory row is not a hidden copy of anything: every volume records the directories it
      // contains, so keeping those would retain one per shared directory per volume and say nothing.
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

  /// The project with its unpacked size summed over the merged name table.
  fn summed(mut self) -> Self {
    self.size_real = self.list_files().map(|file| file.size_real).sum();
    self
  }

  /// The volumes [`Self::new`] would read at a path, in the order it merges them.
  ///
  /// # Errors
  ///
  /// Returns an error when a descendant of the path cannot be walked.
  pub fn discover_volumes(path: impl AsRef<Path>) -> XrfResult<Vec<PathBuf>> {
    ArchiveVolumeDiscovery::discover(path.as_ref(), usize::MAX)
  }

  /// The volume an entry's payload sits in.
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

  /// The block table of the volume at `volume` of [`Self::list_archives`].
  pub(crate) fn get_blocks(&self, volume: usize) -> &ArchiveBlockTable {
    &self.blocks[volume]
  }

  /// Volumes in merge order: a later one wins the name table, so a caller searching them as separate sources must
  /// search them in reverse to resolve an entry to the bytes this project's table names. A descriptor's
  /// [`ArchiveFileDescriptor::volume`] is a position here.
  pub fn list_archives(&self) -> &[ArchiveDescriptor] {
    &self.archives
  }

  /// The tightest path holding exactly these volumes: the volume itself when one file was read, the volumes' common
  /// parent when a directory was walked. Mounting it reaches this project's entries and no others, which is what a
  /// caller reading an entry's bytes back out of the filesystem needs.
  pub fn get_root(&self) -> &Path {
    &self.root
  }

  /// Bytes the merged name table's entries occupy once unpacked.
  pub fn get_real_size(&self) -> u64 {
    self.size_real
  }

  /// Bytes the merged name table's entries occupy as stored.
  pub fn sum_compressed_size(&self) -> u64 {
    self.list_files().map(|file| file.size_compressed).sum()
  }

  /// Every row of every volume, displaced copies and directory records included, in merge order: by volume, then by
  /// row. A row's index here is its position, which [`Self::get_entry`] reads back.
  pub fn list_entries(&self) -> &[ArchiveFileDescriptor] {
    &self.entries
  }

  /// The row at `position` of [`Self::list_entries`], or none past the end.
  pub fn get_entry(&self, position: u32) -> Option<&ArchiveFileDescriptor> {
    self.entries.get(position as usize)
  }

  /// The row the merged name table answers `name` with, if it holds the name.
  pub fn find_file(&self, name: &str) -> Option<&ArchiveFileDescriptor> {
    self.names.get(name).map(|position| &self.entries[*position as usize])
  }

  /// The rows the merged name table answers with, one per name, directory records included, in merge order.
  pub fn list_files(&self) -> impl Iterator<Item = &ArchiveFileDescriptor> {
    self
      .entries
      .iter()
      .zip(&self.answers)
      .filter_map(|(entry, answers)| answers.then_some(entry))
  }

  /// File rows a later row overwrote in the merge, in the order they were displaced. Displaced directory records are
  /// left out.
  pub fn list_shadowed(&self) -> impl ExactSizeIterator<Item = &ArchiveFileDescriptor> {
    self.shadowed.iter().map(|position| &self.entries[*position as usize])
  }

  /// Names of the merged name table, files and directory records alike.
  pub fn count_names(&self) -> usize {
    self.names.len()
  }

  /// Entries of the merged name table that are files, leaving out the directory records a volume also lists.
  pub fn count_files(&self) -> usize {
    self.list_files().filter(|entry| !entry.is_directory).count()
  }

  /// Directory records of the merged name table, which name a directory rather than hold bytes.
  pub fn count_directories(&self) -> usize {
    self.names.len() - self.count_files()
  }

  /// The deepest directory every volume sits under.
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

  /// Opens every volume of the set, once, for as long as the returned value lives.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a volume cannot be opened or its length cannot be read.
  pub fn open_volumes(&self) -> XrfResult<ArchiveOpenVolumes<'_>> {
    ArchiveOpenVolumes::open(self)
  }

  /// Opens only the volume an entry sits in, for as long as the returned value lives, to read that entry alone.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the entry names a volume outside this project, and an IO error when its volume
  /// cannot be opened or its length cannot be read.
  pub fn open_volume_of(&self, descriptor: &ArchiveFileDescriptor) -> XrfResult<ArchiveOpenVolumes<'_>> {
    ArchiveOpenVolumes::open_one(self, descriptor)
  }

  /// Reads one archived file into memory, decompressing it when it is stored compressed.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when the merged name table holds no such entry, and an error when a volume cannot be
  /// opened or the payload cannot be read or verified.
  pub fn read_file_bytes(&self, name: &str) -> XrfResult<Vec<u8>> {
    let descriptor: &ArchiveFileDescriptor = self.get_file(name)?;

    self.open_volume_of(descriptor)?.read_bytes(descriptor)
  }

  /// Reads one archived file as text, if `policy` admits it.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry is absent, the policy refuses it, or its bytes cannot be read or decoded.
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

  /// The payloads more than one entry of this project locates, in volume and offset order.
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
    // `CLocatorAPI::Register` overwrites a name it already holds, within one volume as across two, so the earlier row
    // is a hidden copy like any a patch displaces.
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

    // Every row is kept once, in merge order, attributed to its volume and row and named where it registers.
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

  /// Writes a volume without metadata holding one stored entry, its payload in a data chunk ahead of its name table.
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
