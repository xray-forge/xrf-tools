use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};

use crate::host_path::format_path;
use crate::staging::StagedFile;

/// Files one run writes into a directory. An unforced run refuses to start when one is already there; a forced run
/// replaces them and removes its own stale ones.
///
/// A run lists its files with [`Self::with_file`], as paths below the directory separated by `/` or `\`, and claims
/// whole families by name prefix with [`Self::with_family`]. Names compare without case, as the game and Windows read
/// them.
#[derive(Clone, Debug)]
pub struct WrittenFiles {
  directory: PathBuf,
  /// Path components of each file below the directory, in lower case.
  files: Vec<Vec<String>>,
  families: Vec<WrittenFamily>,
}

/// Files a run owns by name prefix, in the run's directory or one below it.
#[derive(Clone, Debug)]
struct WrittenFamily {
  /// Path components of the family's directory, in lower case; empty for the run's directory itself.
  directory: Vec<String>,
  /// Prefix of each member's name, in lower case.
  prefix: String,
}

impl WrittenFiles {
  /// Files a refusal names before it only counts the rest.
  const NAMED_IN_REFUSAL: usize = 5;

  pub fn new(directory: &Path) -> Self {
    Self {
      directory: directory.to_path_buf(),
      files: Vec::new(),
      families: Vec::new(),
    }
  }

  /// Creates the set for a run that writes only the file or directory `path`.
  pub fn of_path(path: &Path) -> Self {
    let output: Self = Self::new(path.parent().unwrap_or_else(|| Path::new("")));

    match path.file_name() {
      Some(name) => output.with_file(&name.to_string_lossy()),
      None => output,
    }
  }

  pub fn get_directory(&self) -> &Path {
    &self.directory
  }

  /// Adds a file the run writes; `name` is a path below the directory.
  #[must_use]
  pub fn with_file(mut self, name: &str) -> Self {
    self.files.push(Self::split(name));
    self
  }

  /// Adds several files the run writes, each a path below the directory.
  #[must_use]
  pub fn with_files<'a>(self, names: impl IntoIterator<Item = &'a str>) -> Self {
    names.into_iter().fold(self, Self::with_file)
  }

  /// Adds every file whose path starts with `prefix`, in that one directory. `meshes/brkbl#` claims every breakable
  /// part in `meshes`, and a prefix ending in a separator, such as `test_level/`, claims the whole directory.
  #[must_use]
  pub fn with_family(mut self, prefix: &str) -> Self {
    let mut directory: Vec<String> = Self::split(prefix);
    let prefix: String = if prefix.ends_with(['/', '\\']) {
      String::new()
    } else {
      directory.pop().unwrap_or_default()
    };

    self.families.push(WrittenFamily { directory, prefix });
    self
  }

  /// Refuses an unforced run when any file it writes is already there.
  ///
  /// # Errors
  ///
  /// Returns an already-exists error naming the files found, or an IO error when the directory cannot be listed.
  pub fn ensure_free(&self, is_forced: bool) -> XrfResult {
    if is_forced {
      return Ok(());
    }

    let mut found: Vec<PathBuf> = self.find_existing()?;

    if found.is_empty() {
      // The disk may take a name for one that it lists otherwise: composed for decomposed, or with a dot at the end.
      found.extend(
        self
          .files
          .iter()
          .map(|file| self.directory.join(file.iter().collect::<PathBuf>()))
          .filter(|path| fs::symlink_metadata(path).is_ok()),
      );
    }

    if found.is_empty() {
      return Ok(());
    }

    let holder: &Path = if self.directory.as_os_str().is_empty() {
      Path::new(".")
    } else {
      &self.directory
    };

    Err(Self::new_replace_refusal(
      &format_path(holder).to_string(),
      &found
        .iter()
        .map(|path| format_path(path.strip_prefix(&self.directory).unwrap_or(path)).to_string())
        .collect::<Vec<String>>(),
    ))
  }

  /// Refuses a run whose directory takes no new file, or for one that is not there, the nearest above it. A run that
  /// writes only after long work calls it first. A file is written there and removed.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when something else stands where a directory would be, a not-found error when no
  /// directory above is there, as on a missing drive, or an IO error when no file can be written.
  pub fn ensure_writable(&self) -> XrfResult {
    let directory: &Path = self
      .directory
      .ancestors()
      .map(|it| if it.as_os_str().is_empty() { Path::new(".") } else { it })
      .find(|it| fs::symlink_metadata(it).is_ok())
      .ok_or_else(|| XrfError::not_found(format!("no directory is above {}", format_path(&self.directory))))?;

    if !directory.is_dir() {
      return Err(XrfError::invalid(format!(
        "{} is not a directory",
        format_path(directory)
      )));
    }

    let probe: PathBuf = StagedFile::name_sibling(&directory.join("run"), "probe")?;

    StagedFile::stage(&probe, &probe, &[]).map_err(|error| {
      XrfError::io(
        format!("nothing can be written in {}: {error}", format_path(directory)),
        error.kind(),
      )
    })?;

    Ok(())
  }

  /// Creates the refusal for an unforced run when `holder` already has the files in `found`. Use it directly when
  /// outputs span several directories. The editor detects this wording to ask before replacing.
  pub fn new_replace_refusal(holder: &str, found: &[String]) -> XrfError {
    let mut named: Vec<&str> = found.iter().take(Self::NAMED_IN_REFUSAL).map(String::as_str).collect();
    let more: String = format!("{} more", found.len().saturating_sub(Self::NAMED_IN_REFUSAL));

    if found.len() > Self::NAMED_IN_REFUSAL {
      named.push(&more);
    }

    XrfError::io(
      format!(
        "{holder} already holds what this run writes ({}); force it to replace them",
        named.join(", ")
      ),
      ErrorKind::AlreadyExists,
    )
  }

  /// Finds the path on disk of each file added with [`Self::with_file`], in that order, matched without case; `None`
  /// when it is missing. Families are not included.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a directory on the way cannot be listed.
  pub fn find_each(&self) -> XrfResult<Vec<Option<PathBuf>>> {
    let mut listings: FoldedListings = FoldedListings::default();

    self
      .files
      .iter()
      .map(|file| listings.find(&self.directory, file))
      .collect()
  }

  /// Finds the run's files already on disk: the named files in the order added, then the members of each family by
  /// name. A missing directory gives none.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a directory on the way cannot be listed.
  pub fn find_existing(&self) -> XrfResult<Vec<PathBuf>> {
    let mut listings: FoldedListings = FoldedListings::default();
    let mut found: Vec<PathBuf> = Vec::new();

    for file in &self.files {
      if let Some(path) = listings.find(&self.directory, file)? {
        found.push(path);
      }
    }

    for family in &self.families {
      let Some(directory) = listings.find(&self.directory, &family.directory)? else {
        continue;
      };
      let mut members: Vec<(String, PathBuf)> = listings
        .list(&directory)?
        .iter()
        .filter(|(folded, _)| folded.starts_with(family.prefix.as_str()))
        .map(|(folded, name)| (folded.clone(), directory.join(name)))
        .filter(|(_, path)| !found.contains(path))
        .collect();

      members.sort();
      found.extend(members.into_iter().map(|(_, path)| path));
    }

    Ok(found)
  }

  /// Removes the run's files on disk that are not among `written`, the paths written this time, and returns those
  /// removed. Paths compare below the directory without case.
  ///
  /// # Errors
  ///
  /// Returns an invalid error, removing nothing, when a written path does not start with the directory as spelled here;
  /// an IO error when a directory cannot be listed or a stale file cannot be removed.
  pub fn remove_stale(&self, written: &[PathBuf]) -> XrfResult<Vec<PathBuf>> {
    self.remove_stale_where(written, |_| true)
  }

  /// Removes stale files as [`Self::remove_stale`] does, but only those `is_removable` accepts, for a family that can
  /// also match files the run did not make. Every file is judged before the first is removed.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::remove_stale`] does.
  pub fn remove_stale_where(
    &self,
    written: &[PathBuf],
    is_removable: impl Fn(&Path) -> bool,
  ) -> XrfResult<Vec<PathBuf>> {
    let written: Vec<String> = written
      .iter()
      .map(|path| self.fold_below(path))
      .collect::<XrfResult<_>>()?;
    let mut stale: Vec<PathBuf> = Vec::new();

    for path in self.find_existing()? {
      if !written.contains(&self.fold_below(&path)?) && path.is_file() && is_removable(&path) {
        stale.push(path);
      }
    }

    for path in &stale {
      fs::remove_file(path)?;
    }

    Ok(stale)
  }

  /// Splits a path below the directory into lowercase components.
  fn split(path: &str) -> Vec<String> {
    path
      .split(['/', '\\'])
      .filter(|component| !component.is_empty())
      .map(Self::fold)
      .collect()
  }

  fn fold(name: &str) -> String {
    name.to_lowercase()
  }

  /// Returns `path` relative to the directory, in lower case and separated by `/`.
  fn fold_below(&self, path: &Path) -> XrfResult<String> {
    let below: &Path = path.strip_prefix(&self.directory).map_err(|_| {
      XrfError::invalid(format!(
        "{} is not below {}, the directory whose stale files a run removes",
        format_path(path),
        format_path(&self.directory)
      ))
    })?;

    Ok(Self::fold(&below.to_string_lossy().replace('\\', "/")))
  }
}

/// Directory listings, each read once, from lowercase name to the name on disk.
#[derive(Default)]
struct FoldedListings(HashMap<PathBuf, HashMap<String, String>>);

impl FoldedListings {
  /// Finds the path `components` name below `directory`, matched without case, or `None` when one is missing.
  fn find(&mut self, directory: &Path, components: &[String]) -> XrfResult<Option<PathBuf>> {
    let mut path: PathBuf = directory.to_path_buf();

    for component in components {
      let Some(name) = self.list(&path)?.get(component).cloned() else {
        return Ok(None);
      };

      path.push(name);
    }

    Ok(Some(path))
  }

  /// Lists `directory` on first use; the listing is empty when it is missing or not a directory.
  fn list(&mut self, directory: &Path) -> XrfResult<&HashMap<String, String>> {
    if !self.0.contains_key(directory) {
      let mut entries: HashMap<String, String> = HashMap::new();
      // A bare file name has an empty directory path, which `read_dir` does not accept as the working directory.
      let listed: &Path = if directory.as_os_str().is_empty() {
        Path::new(".")
      } else {
        directory
      };

      match fs::read_dir(listed) {
        Ok(read) => {
          for entry in read {
            let name: String = entry?.file_name().to_string_lossy().into_owned();

            entries.insert(WrittenFiles::fold(&name), name);
          }
        }
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {}
        Err(error) => return Err(error.into()),
      }

      self.0.insert(directory.to_path_buf(), entries);
    }

    Ok(&self.0[directory])
  }
}
