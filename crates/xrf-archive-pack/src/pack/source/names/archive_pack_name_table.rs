//! Table of the engine names one packing run registers.

use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayLogicalPath;

use crate::pack::config::ArchivePackConfig;
use crate::pack::source::{ArchivePackEntry, ArchivePackNameCollision, ArchivePackOrigin};

/// Files and directories of one packing run, one per name folded as `CLocatorAPI::Register` does, in the order of those
/// names.
#[derive(Debug)]
pub(crate) struct ArchivePackNameTable {
  files: Vec<ArchivePackEntry>,
  /// Directory names, written to every volume as rows without a payload.
  directories: Vec<String>,
}

impl ArchivePackNameTable {
  /// Creates the table from the found files and directories.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a name the engine cannot address, and for engine names that more than one file
  /// claims.
  pub(crate) fn register(
    config: &ArchivePackConfig,
    files: Vec<ArchivePackEntry>,
    directories: Vec<String>,
  ) -> XrfResult<Self> {
    let registered: ArchivePackNameRegistration = Self::register_files(files)?;

    if !registered.collisions.is_empty() {
      return Err(ArchivePackNameCollision::describe_refusal(
        config,
        &registered.collisions,
      ));
    }

    Ok(Self {
      files: registered.rows,
      directories: Self::register_directories(directories)?,
    })
  }

  pub(crate) fn get_files(&self) -> &[ArchivePackEntry] {
    &self.files
  }

  pub(crate) fn get_directories(&self) -> &[String] {
    &self.directories
  }

  /// Returns the files with one row per engine name, and every name that several files claim.
  fn register_files(files: Vec<ArchivePackEntry>) -> XrfResult<ArchivePackNameRegistration> {
    let mut keyed: Vec<(String, ArchivePackEntry)> = files
      .into_iter()
      .map(|file| Ok((Self::fold_engine_name(&file.name)?, file)))
      .collect::<XrfResult<_>>()?;

    keyed.sort_unstable_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.name.cmp(&right.1.name)));

    let mut registration: ArchivePackNameRegistration = ArchivePackNameRegistration::with_capacity(keyed.len());

    for (engine_name, file) in keyed {
      registration.claim(engine_name, file);
    }

    Ok(registration.finish())
  }

  /// Returns the directories with one row per engine name, keeping the first spelling of each in sorted order.
  fn register_directories(directories: Vec<String>) -> XrfResult<Vec<String>> {
    let mut keyed: Vec<(String, String)> = directories
      .into_iter()
      .map(|directory| Ok((Self::fold_engine_name(&directory)?, directory)))
      .collect::<XrfResult<_>>()?;

    keyed.sort_unstable_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
    keyed.dedup_by(|later, earlier| later.0 == earlier.0);

    Ok(keyed.into_iter().map(|(_, directory)| directory).collect())
  }

  /// Returns the engine name `CLocatorAPI::Register` folds an authored name to.
  fn fold_engine_name(name: &str) -> XrfResult<String> {
    XrayLogicalPath::normalize(name).map_err(|error| {
      XrfError::invalid(format!(
        "Packing source entry '{name}' is not a name the engine can address: {error}"
      ))
    })
  }

  /// Returns whether two origins are the same file.
  fn is_same_file(left: &ArchivePackOrigin, right: &ArchivePackOrigin) -> bool {
    match (left, right) {
      (ArchivePackOrigin::Host(left), ArchivePackOrigin::Host(right)) => {
        match (xrf_fs::canonicalize(left), xrf_fs::canonicalize(right)) {
          (Ok(left), Ok(right)) => left == right,
          _ => false,
        }
      }
      (ArchivePackOrigin::Mounted, ArchivePackOrigin::Mounted) => true,
      _ => false,
    }
  }
}

/// Registration of files sorted by engine name.
struct ArchivePackNameRegistration {
  rows: Vec<ArchivePackEntry>,
  collisions: Vec<ArchivePackNameCollision>,
  /// Distinct files that claim the current engine name.
  claimants: Vec<(String, ArchivePackEntry)>,
}

impl ArchivePackNameRegistration {
  /// Creates a registration with room for every row, so it never reallocates beside the sorted input.
  fn with_capacity(rows: usize) -> Self {
    Self {
      rows: Vec::with_capacity(rows),
      collisions: Vec::new(),
      claimants: Vec::new(),
    }
  }

  /// Adds the next file, ignoring a repeat of one already claiming the same engine name.
  fn claim(&mut self, engine_name: String, file: ArchivePackEntry) {
    if self
      .claimants
      .first()
      .is_some_and(|(claimed, _)| *claimed != engine_name)
    {
      self.settle();
    }

    let is_registered: bool = self.claimants.iter().any(|(_, claimant)| {
      claimant.name == file.name || ArchivePackNameTable::is_same_file(&claimant.origin, &file.origin)
    });

    if !is_registered {
      self.claimants.push((engine_name, file));
    }
  }

  /// Closes the current engine name: one claimant becomes a row, several become a collision.
  fn settle(&mut self) {
    if self.claimants.len() > 1 {
      self.collisions.push(ArchivePackNameCollision {
        engine_name: self.claimants[0].0.clone(),
        spellings: self.claimants.drain(..).map(|(_, file)| file.name).collect(),
      });
    } else if let Some((_, file)) = self.claimants.pop() {
      self.rows.push(file);
    }
  }

  /// Closes the last engine name and returns the registration.
  fn finish(mut self) -> Self {
    self.settle();

    self
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xrf_error::XrfResult;
  use xrf_testing::GeneratedResources;

  use super::ArchivePackNameTable;
  use crate::pack::config::ArchivePackConfig;
  use crate::pack::source::ArchivePackEntry;

  fn entries(names: &[&str]) -> Vec<ArchivePackEntry> {
    names
      .iter()
      .map(|name| ArchivePackEntry::of_host(*name, Path::new("gamedata").join(name.replace('\\', "/"))))
      .collect()
  }

  fn register(files: &[&str], directories: &[&str]) -> XrfResult<ArchivePackNameTable> {
    ArchivePackNameTable::register(
      &ArchivePackConfig::new("gamedata", "db", "packed"),
      entries(files),
      directories.iter().map(|name| String::from(*name)).collect(),
    )
  }

  fn file_names(table: &ArchivePackNameTable) -> Vec<&str> {
    table.get_files().iter().map(|file| file.name.as_str()).collect()
  }

  #[test]
  fn a_case_only_pair_of_distinct_files_is_refused_naming_both() {
    let message: String = register(&["textures\\wall.dds", "textures\\A.dds", "textures\\a.dds"], &[])
      .expect_err("a pair the engine folds is refused")
      .to_string();

    assert!(
      message.contains("'textures\\A.dds' and 'textures\\a.dds' both register as 'textures\\a.dds'"),
      "'{message}' names both spellings and the engine name"
    );
    assert!(message.contains("1 engine name(s)"), "'{message}' counts the names");
  }

  #[test]
  fn three_spellings_of_one_engine_name_are_one_refusal() {
    let message: String = register(&["textures\\a.dds", "textures\\A.DDS", "textures\\A.dds"], &[])
      .expect_err("three files under one name are refused")
      .to_string();

    assert!(
      message.contains("'textures\\A.DDS', 'textures\\A.dds' and 'textures\\a.dds' all register as 'textures\\a.dds'"),
      "'{message}' reports one name claimed three times, not two pairs"
    );
    assert!(message.contains("1 engine name(s)"), "'{message}' counts the names");
  }

  #[test]
  fn every_claimed_name_is_reported_so_one_run_shows_them_all() {
    let message: String = register(
      &[
        "configs\\System.ltx",
        "configs\\system.ltx",
        "Textures\\a.dds",
        "textures\\a.dds",
      ],
      &[],
    )
    .expect_err("both names are refused")
    .to_string();

    for expected in ["'configs\\System.ltx'", "'Textures\\a.dds'", "2 engine name(s)"] {
      assert!(message.contains(expected), "'{message}' names {expected}");
    }
  }

  #[test]
  fn one_file_named_twice_registers_once() {
    // `[include_files]` may name a file the directory walk also found.
    let table: ArchivePackNameTable = register(&["configs\\system.ltx", "configs\\system.ltx", "configs\\a.ltx"], &[])
      .expect("a repeated name is not a collision");

    assert_eq!(file_names(&table), ["configs\\a.ltx", "configs\\system.ltx"]);
  }

  #[test]
  fn two_spellings_of_one_host_file_register_once_under_the_first() {
    // On a case-insensitive host `[include_files]` may spell a walked file differently, and both names reach one file.
    let root: PathBuf = GeneratedResources::path("archive_pack_name_table/two_spellings_of_one_host_file");
    let path: PathBuf = root.join("system.ltx");

    xrf_fs::create_dir_all(&root).expect("scratch directory");
    xrf_fs::write(&path, b"[section]").expect("scratch file");

    let files: Vec<ArchivePackEntry> = ["configs\\system.ltx", "Configs\\System.ltx"]
      .into_iter()
      .map(|name| ArchivePackEntry::of_host(name, path.clone()))
      .collect();

    let table: ArchivePackNameTable =
      ArchivePackNameTable::register(&ArchivePackConfig::new(&root, "db", "packed"), files, Vec::new())
        .expect("one file under two spellings is one payload");

    assert_eq!(file_names(&table), ["Configs\\System.ltx"]);
  }

  #[test]
  fn files_come_out_in_the_order_the_engine_table_iterates() {
    // Byte order would put `Zeta` before `alpha`, but the engine sorts by the folded name.
    let table: ArchivePackNameTable =
      register(&["configs\\Zeta.ltx", "configs\\beta.ltx", "configs\\alpha.ltx"], &[]).expect("distinct names");

    assert_eq!(
      file_names(&table),
      ["configs\\alpha.ltx", "configs\\beta.ltx", "configs\\Zeta.ltx"]
    );
  }

  #[test]
  fn a_folded_pair_of_directories_registers_once() {
    // Two directory rows that fold together lose nothing, so they are not a collision.
    let table: ArchivePackNameTable =
      register(&[], &["textures", "Textures", "configs", "configs"]).expect("directory rows never collide");

    assert_eq!(table.get_directories(), ["configs", "Textures"]);
  }

  #[test]
  fn a_name_the_engine_cannot_address_is_refused() {
    let message: String = register(&["configs\\..\\system.ltx"], &[])
      .expect_err("a traversal is not an engine name")
      .to_string();

    assert!(
      message.contains("'configs\\..\\system.ltx'"),
      "'{message}' names the entry"
    );
  }
}
