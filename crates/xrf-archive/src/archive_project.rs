use std::path::{Component, Components, Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;
use xrf_chunk::FormatWidth;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::archive_read_policy::ArchiveReadPolicy;
use crate::archive_read_result::ArchiveReadResult;
use crate::archive_volume_discovery::ArchiveVolumeDiscovery;
use crate::payload::{ArchiveOpenVolumes, ArchiveSharedPayload};
use crate::volume::{
  ArchiveDescriptor, ArchiveEntryNaming, ArchiveFileDescriptor, ArchiveReader, ArchiveVolumeContents,
};

/// One volume set at a caller-given path, merged into a single name table. Entries merge by their registered path, so
/// the same authored name under two entry points stays two entries ([`ArchiveDescriptor::join_entry_name`]).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveProject {
  /// Volumes in merge order: a later one wins the name table, so a caller searching them as separate sources must
  /// search them in reverse to resolve an entry to the bytes this project's table names.
  pub archives: Vec<ArchiveDescriptor>,
  /// Entries keyed by their name within the project, which is the same allocation each descriptor carries as its
  /// `name`.
  #[cfg_attr(feature = "typescript-bindings", specta(type = HashMap<String, ArchiveFileDescriptor>))]
  pub files: HashMap<Arc<str>, ArchiveFileDescriptor>,
  /// Entries a later volume overwrote in the merge, in the order they were displaced.
  pub shadowed: Vec<ArchiveFileDescriptor>,
  /// The tightest path holding exactly these volumes: the volume itself when one file was read, the volumes' common
  /// parent when a directory was walked. Mounting it reaches this project's entries and no others, which is what a
  /// caller reading an entry's bytes back out of the filesystem needs.
  pub root: PathBuf,
  /// Bytes the merged name table's entries occupy once unpacked, summed when the set was read.
  pub size_real: u64,
}

impl ArchiveProject {
  /// Reads one archive file or all archive volumes recursively under a directory.
  ///
  /// # Errors
  ///
  /// Returns an error when the path cannot be walked, no archive volume is found, or a volume cannot be read.
  pub fn new(path: impl AsRef<Path>) -> XrfResult<Self> {
    Self::read_to_depth(path.as_ref(), usize::MAX)
  }

  /// Reads one archive file or archive volumes directly under a directory.
  ///
  /// # Errors
  ///
  /// Returns an error when the path cannot be walked, no archive volume is found, or a volume cannot be read.
  pub fn new_shallow(path: impl AsRef<Path>) -> XrfResult<Self> {
    Self::read_to_depth(path.as_ref(), 1)
  }

  fn read_to_depth(path: &Path, depth: usize) -> XrfResult<Self> {
    let mut files: HashMap<Arc<str>, ArchiveFileDescriptor> = HashMap::new();
    let mut shadowed: Vec<ArchiveFileDescriptor> = Vec::new();
    let is_single_volume: bool = path.is_file();

    if !is_single_volume {
      log::debug!("Reading archive directory: {}", format_path(path));
    }

    let volumes: Vec<PathBuf> = ArchiveVolumeDiscovery::discover(path, depth)?;
    let mut archives: Vec<ArchiveDescriptor> = Vec::with_capacity(volumes.len());

    for (index, volume) in volumes.iter().enumerate() {
      log::debug!("Reading archive file: {}", format_path(volume));

      // A set of more than `u32::MAX` volumes cannot be described by the format, and a silent narrowing here would
      // attribute entries to the wrong file rather than refusing the set.
      let index: u32 = u32::narrow(index, "archive volume count")?;
      let ArchiveVolumeContents {
        descriptor: archive,
        entries,
      } = ArchiveReader::from_path(volume)?.read_archive()?;
      let naming: ArchiveEntryNaming = ArchiveEntryNaming::of(&archive);

      // Volumes merge in order, so a later one overwrites an entry an earlier one registers at the same place. The
      // displaced entry is kept rather than dropped: it is the copy a patch volume replaced, and nothing downstream can
      // reconstruct it once the table has folded. Attributing each entry here is the only point that knows both the
      // entry and which volume of the set it arrived from.
      // Rows merge in the volume's order too, so a name one volume lists twice answers with its later row, as
      // `CLocatorAPI::Register` overwrites it, and the earlier row is shadowed like any other displaced copy.
      // Room for every row before the merge, so the table grows once per volume rather than doubling its way there;
      // a patch volume's names that land on existing ones leave the reserve unused, which the next volume takes.
      files.reserve(entries.len());

      for entry in entries {
        let entry: ArchiveFileDescriptor = entry.in_volume(index).named_by(&naming);

        // A displaced directory row is not a hidden copy of anything: every volume records the directories it
        // contains, so keeping those would retain one per shared directory per volume and say nothing.
        if let Some(displaced) = files.insert(Arc::clone(&entry.name), entry)
          && !displaced.is_directory
        {
          shadowed.push(displaced);
        }
      }

      archives.push(archive);
    }

    if archives.is_empty() {
      return Err(XrfError::invalid(format!(
        "Unable to read archives at location {}",
        format_path(path)
      )));
    }

    // A named volume is its own root. Its parent would be a wider path than the project, and mounting that to read an
    // entry back would answer out of whichever sibling volume shadows the name.
    let root: PathBuf = if is_single_volume {
      path.to_path_buf()
    } else {
      Self::root_from_volumes(&volumes)
    };
    let size_real: u64 = files.values().map(|file| u64::from(file.size_real)).sum();

    Ok(Self {
      archives,
      files,
      shadowed,
      root,
      size_real,
    })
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

  /// Bytes the merged name table's entries occupy once unpacked.
  pub fn get_real_size(&self) -> u64 {
    self.size_real
  }

  /// Bytes the merged name table's entries occupy as stored.
  pub fn sum_compressed_size(&self) -> u64 {
    self.files.values().map(|file| u64::from(file.size_compressed)).sum()
  }

  /// Entries of the merged name table that are files, leaving out the directory records a volume also lists.
  pub fn count_files(&self) -> usize {
    self.files.values().filter(|entry| !entry.is_directory).count()
  }

  /// Directory records of the merged name table, which name a folder rather than hold bytes.
  pub fn count_directories(&self) -> usize {
    self.files.len() - self.count_files()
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

    policy.assert_can_read_as_text(name, descriptor.size_real)?;

    ArchiveReadResult::decode(
      name,
      &self.open_volume_of(descriptor)?.read_bytes(descriptor)?,
      descriptor.size_real,
    )
  }

  fn get_file(&self, name: &str) -> XrfResult<&ArchiveFileDescriptor> {
    self
      .files
      .get(name)
      .ok_or_else(|| XrfError::not_found(format!("Cannot read '{name}' - no such file in the archive.")))
  }

  /// The payloads more than one entry of this project locates, in volume and offset order.
  pub fn list_shared_payloads(&self) -> Vec<ArchiveSharedPayload> {
    ArchiveSharedPayload::derive(self.files.values())
  }
}

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::{Path, PathBuf};

  use xrf_chunk::XrayWrite;
  use xrf_testing::GeneratedResources;

  use super::ArchiveProject;
  use crate::volume::ArchiveFileDescriptor;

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

    fs::write(&path, bytes).expect("volume written");

    let project: ArchiveProject = ArchiveProject::new(&path).expect("the volume opens");

    assert_eq!(project.files["configs\\system.ltx"].crc, 2, "the later row answers");
    assert_eq!(
      project.shadowed.iter().map(|entry| entry.crc).collect::<Vec<u32>>(),
      [1],
      "the earlier row is kept as shadowed"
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

    fs::write(path, bytes).expect("volume written");
  }

  #[test]
  fn reading_one_entry_opens_only_its_own_volume() {
    let root: PathBuf = GeneratedResources::create_dir("archive_project/one_volume").expect("scratch root");

    write_stored_volume(&root.join("base.db0"), "configs\\a.ltx", b"[a]");
    write_stored_volume(&root.join("base.db1"), "configs\\b.ltx", b"[b]");

    let project: ArchiveProject = ArchiveProject::new(&root).expect("the set opens");

    fs::remove_file(root.join("base.db0")).expect("the other volume is removed");

    assert_eq!(
      project.read_file_bytes("configs\\b.ltx").expect("its own volume opens"),
      b"[b]"
    );
    assert!(project.read_file_bytes("configs\\a.ltx").is_err(), "its volume is gone");
    assert!(
      project.open_volumes().is_err(),
      "every volume is opened for a run over the set"
    );

    let descriptor: &ArchiveFileDescriptor = &project.files["configs\\b.ltx"];
    let other: &ArchiveFileDescriptor = &project.files["configs\\a.ltx"];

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
