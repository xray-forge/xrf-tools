//! Collection of what the rules left out of a packing run.

use xrf_extension::XrayExtension;

use crate::pack::source::{ArchivePackExcludedDirectory, ArchivePackSkipReason, ArchivePackSkippedFile};

/// Omissions of one walk: files are always counted, but names are kept only when recording is on.
#[derive(Debug, Default)]
pub(crate) struct ArchivePackOmissions {
  is_recording: bool,
  count: usize,
  textures_count: usize,
  files: Vec<ArchivePackSkippedFile>,
  directories: Vec<ArchivePackExcludedDirectory>,
}

impl ArchivePackOmissions {
  pub(crate) fn new(is_recording: bool) -> Self {
    Self {
      is_recording,
      ..Self::default()
    }
  }

  /// Returns an empty collector with the same recording setting.
  pub(crate) fn new_sibling(&self) -> Self {
    Self::new(self.is_recording)
  }

  /// Counts a skipped file, keeping its name when recording is on.
  pub(crate) fn record_file(&mut self, name: String, reason: ArchivePackSkipReason) {
    self.count += 1;

    // The list covers a `.dds` only for the texture directory it lies in.
    if reason == ArchivePackSkipReason::SkipList && XrayExtension::Dds.matches(&name) {
      self.textures_count += 1;
    }

    if self.is_recording {
      self.files.push(ArchivePackSkippedFile { name, reason });
    }
  }

  /// Keeps an excluded directory when recording is on.
  pub(crate) fn record_directory(&mut self, directory: ArchivePackExcludedDirectory) {
    if self.is_recording {
      self.directories.push(directory);
    }
  }

  /// Adds everything another collector holds.
  pub(crate) fn absorb(&mut self, other: Self) {
    self.count += other.count;
    self.textures_count += other.textures_count;
    self.files.extend(other.files);
    self.directories.extend(other.directories);
  }

  /// Returns the omissions sorted by name, so equal trees report them in the same order.
  pub(crate) fn finish(mut self) -> Self {
    self.files.sort_unstable_by(|left, right| left.name.cmp(&right.name));
    self.files.dedup_by(|later, earlier| later.name == earlier.name);

    self
      .directories
      .sort_unstable_by(|left, right| left.name.cmp(&right.name));
    self.directories.dedup_by(|later, earlier| later.name == earlier.name);

    self
  }

  /// Returns the number of skipped files, whether or not their names were kept.
  pub(crate) const fn get_count(&self) -> usize {
    self.count
  }

  /// Returns the number of textures the built-in skip list left out.
  pub(crate) const fn get_textures_count(&self) -> usize {
    self.textures_count
  }

  pub(crate) fn get_files(&self) -> &[ArchivePackSkippedFile] {
    &self.files
  }

  pub(crate) fn get_directories(&self) -> &[ArchivePackExcludedDirectory] {
    &self.directories
  }
}

#[cfg(test)]
mod tests {
  use super::ArchivePackOmissions;
  use crate::pack::source::{ArchivePackExcludedDirectory, ArchivePackSkipReason};

  fn omissions(is_recording: bool) -> ArchivePackOmissions {
    let mut omitted: ArchivePackOmissions = ArchivePackOmissions::new(is_recording);

    omitted.record_file(String::from("readme.txt"), ArchivePackSkipReason::SkipList);
    omitted.record_file(String::from("notes.md"), ArchivePackSkipReason::ExcludedExtension);
    omitted.record_directory(ArchivePackExcludedDirectory {
      name: String::from("text"),
      is_recursive: false,
    });

    let mut pruned: ArchivePackOmissions = omitted.new_sibling();

    pruned.record_directory(ArchivePackExcludedDirectory {
      name: String::from("misc"),
      is_recursive: true,
    });
    // Reached again through a second included root.
    pruned.record_directory(ArchivePackExcludedDirectory {
      name: String::from("misc"),
      is_recursive: true,
    });
    omitted.absorb(pruned);

    omitted.finish()
  }

  #[test]
  fn a_quiet_run_counts_what_it_rejected_and_keeps_no_name() {
    let omitted: ArchivePackOmissions = omissions(false);

    assert_eq!(omitted.get_count(), 2);
    assert!(omitted.get_files().is_empty());
    assert!(omitted.get_directories().is_empty());
  }

  #[test]
  fn counts_only_textures_the_skip_list_left_out() {
    let mut omitted: ArchivePackOmissions = ArchivePackOmissions::new(false);
    let mut nested: ArchivePackOmissions = omitted.new_sibling();

    omitted.record_file(
      String::from("Textures\\terrain\\terrain_swamp.DDS"),
      ArchivePackSkipReason::SkipList,
    );
    // The author asked for this one, and the engine loads none of the others.
    omitted.record_file(
      String::from("textures\\wall.dds"),
      ArchivePackSkipReason::ExcludedExtension,
    );
    omitted.record_file(String::from("textures\\wall.tga"), ArchivePackSkipReason::SkipList);
    omitted.record_file(String::from("textures\\wall_nmap.thm"), ArchivePackSkipReason::SkipList);
    nested.record_file(
      String::from("gamedata\\textures\\lod\\lod_wall.dds"),
      ArchivePackSkipReason::SkipList,
    );
    omitted.absorb(nested);

    assert_eq!(omitted.get_count(), 5);
    assert_eq!(omitted.get_textures_count(), 2);
  }

  #[test]
  fn a_recorded_run_orders_both_groups_by_name_and_says_each_once() {
    let omitted: ArchivePackOmissions = omissions(true);

    assert_eq!(omitted.get_count(), 2);
    assert_eq!(
      omitted.get_files().iter().map(|file| &file.name).collect::<Vec<_>>(),
      ["notes.md", "readme.txt"]
    );
    // `misc` is listed once, and both kinds of exclusion sort together.
    assert_eq!(
      omitted
        .get_directories()
        .iter()
        .map(|directory| (directory.name.as_str(), directory.is_recursive))
        .collect::<Vec<_>>(),
      [("misc", true), ("text", false)]
    );
  }
}
