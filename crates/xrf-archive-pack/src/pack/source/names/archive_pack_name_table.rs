//! The engine-name table one packing run registers: what makes each collected name a row the engine can read.

use std::fs;

use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayLogicalPath;

use crate::pack::config::ArchivePackConfig;
use crate::pack::source::{ArchivePackEntry, ArchivePackNameCollision, ArchivePackOrigin};

/// Every file and directory one packing run writes, under the name `CLocatorAPI::Register` folds it to, once each, in
/// the order the engine's own table iterates.
#[derive(Debug)]
pub(crate) struct ArchivePackNameTable {
  files: Vec<ArchivePackEntry>,
  /// Written as zero-payload rows with a trailing separator, so any single volume lists the whole tree.
  directories: Vec<String>,
}

impl ArchivePackNameTable {
  /// Register what the walk found, refusing a set the engine would fold into fewer files.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a name the engine cannot address, and for any engine name more than one file claims.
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

  /// Register the files by engine name: one row per name, and every name more than one file claims.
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

  /// Register the directories by engine name, keeping the first spelling of each.
  fn register_directories(directories: Vec<String>) -> XrfResult<Vec<String>> {
    let mut keyed: Vec<(String, String)> = directories
      .into_iter()
      .map(|directory| Ok((Self::fold_engine_name(&directory)?, directory)))
      .collect::<XrfResult<_>>()?;

    keyed.sort_unstable_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
    keyed.dedup_by(|later, earlier| later.0 == earlier.0);

    Ok(keyed.into_iter().map(|(_, directory)| directory).collect())
  }

  /// The name `Register` folds an authored one to.
  fn fold_engine_name(name: &str) -> XrfResult<String> {
    XrayLogicalPath::normalize(name).map_err(|error| {
      XrfError::invalid(format!(
        "Packing source entry '{name}' is not a name the engine can address: {error}"
      ))
    })
  }

  /// Whether two origins reach one file.
  fn is_same_file(left: &ArchivePackOrigin, right: &ArchivePackOrigin) -> bool {
    match (left, right) {
      (ArchivePackOrigin::Host(left), ArchivePackOrigin::Host(right)) => {
        match (fs::canonicalize(left), fs::canonicalize(right)) {
          (Ok(left), Ok(right)) => left == right,
          _ => false,
        }
      }
      (ArchivePackOrigin::Mounted, ArchivePackOrigin::Mounted) => true,
      _ => false,
    }
  }
}

/// Registration in progress over sorted rows.
struct ArchivePackNameRegistration {
  rows: Vec<ArchivePackEntry>,
  collisions: Vec<ArchivePackNameCollision>,
  /// The distinct files claiming the engine name under registration, which sorted input hands over as one run.
  claimants: Vec<(String, ArchivePackEntry)>,
}

impl ArchivePackNameRegistration {
  /// Room for every row up front, so registering never reallocates while the keyed rows are still held beside it.
  fn with_capacity(rows: usize) -> Self {
    Self {
      rows: Vec::with_capacity(rows),
      collisions: Vec::new(),
      claimants: Vec::new(),
    }
  }

  /// Take the next row: the same name again, or one file more claiming the name under registration, or a new name.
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

  /// Close the name under registration: one claimant is its row, several are a collision.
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

  /// Close the last name, leaving every row and every collision.
  fn finish(mut self) -> Self {
    self.settle();

    self
  }
}

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::{Path, PathBuf};

  use xrf_error::XrfResult;
  use xrf_testing::GeneratedResources;

  use super::ArchivePackNameTable;
  use crate::pack::config::ArchivePackConfig;
  use crate::pack::source::ArchivePackEntry;

  /// Rows the way the walk would hand them over, against host paths that need not exist.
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
    // `[include_files]` naming a file the directory walk also reached: one payload, one row.
    let table: ArchivePackNameTable = register(&["configs\\system.ltx", "configs\\system.ltx", "configs\\a.ltx"], &[])
      .expect("a repeated name is not a collision");

    assert_eq!(file_names(&table), ["configs\\a.ltx", "configs\\system.ltx"]);
  }

  #[test]
  fn two_spellings_of_one_host_file_register_once_under_the_first() {
    // What a case-insensitive host produces when `[include_files]` spells a walked file differently: both names reach
    // one file, so the engine would get the same bytes either way and there is nothing to refuse.
    let root: PathBuf = GeneratedResources::path("archive_pack_name_table/two_spellings_of_one_host_file");
    let path: PathBuf = root.join("system.ltx");

    fs::create_dir_all(&root).expect("scratch directory");
    fs::write(&path, b"[section]").expect("scratch file");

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
    // Byte order would put `Zeta` before `alpha`; the engine's table is keyed by the folded name.
    let table: ArchivePackNameTable =
      register(&["configs\\Zeta.ltx", "configs\\beta.ltx", "configs\\alpha.ltx"], &[]).expect("distinct names");

    assert_eq!(
      file_names(&table),
      ["configs\\alpha.ltx", "configs\\beta.ltx", "configs\\Zeta.ltx"]
    );
  }

  #[test]
  fn a_folded_pair_of_directories_registers_once() {
    // Nothing is lost when two directory rows fold together, so the pair is not a collision; one row lists the
    // directory.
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
